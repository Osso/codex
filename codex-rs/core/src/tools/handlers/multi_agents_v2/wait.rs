use super::*;
use crate::session::session::Session;
use crate::session::turn_context::TurnContext;
use crate::session::InputQueueActivity;
use crate::tools::handlers::multi_agents_spec::WaitAgentTimeoutOptions;
use crate::tools::handlers::multi_agents_spec::create_wait_agent_tool_v2;
use crate::turn_timing::now_unix_timestamp_ms;
use codex_protocol::ThreadId;
use codex_tools::ToolSpec;
use std::collections::HashMap;
use std::time::Duration;
use tokio::time::Instant;
use tokio::time::timeout_at;

#[derive(Default)]
pub(crate) struct Handler {
    options: WaitAgentTimeoutOptions,
}

impl Handler {
    pub(crate) fn new(options: WaitAgentTimeoutOptions) -> Self {
        Self { options }
    }
}

impl ToolExecutor<ToolInvocation> for Handler {
    fn tool_name(&self) -> ToolName {
        ToolName::plain("wait_agent")
    }

    fn spec(&self) -> ToolSpec {
        create_wait_agent_tool_v2(self.options)
    }

    fn handle(&self, invocation: ToolInvocation) -> codex_tools::ToolExecutorFuture<'_> {
        Box::pin(self.handle_call(invocation))
    }
}

impl Handler {
    async fn handle_call(
        &self,
        invocation: ToolInvocation,
    ) -> Result<Box<dyn crate::tools::context::ToolOutput>, FunctionCallError> {
        let ToolInvocation {
            session,
            turn,
            payload,
            call_id,
            ..
        } = invocation;
        let arguments = function_arguments(payload)?;
        let args: WaitArgs = parse_arguments(&arguments)?;
        let min_timeout_ms = turn
            .config
            .multi_agent_v2
            .min_wait_timeout_ms
            .clamp(1, MAX_WAIT_TIMEOUT_MS);
        let timeout_ms = validated_timeout_ms(args.timeout_ms, min_timeout_ms)?;

        let turn_state = session
            .input_queue
            .turn_state_for_sub_id(&session.active_turn, &turn.sub_id)
            .await;
        let (mut activity_rx, pending_activity) = session
            .input_queue
            .subscribe_activity(turn_state.as_deref())
            .await;

        session
            .services
            .agent_control
            .register_session_root(session.conversation_id, &turn.session_source);
        let descendant_prefix = descendant_prefix(&turn);
        let descendant_statuses =
            list_descendant_agent_statuses(&session, &turn, &descendant_prefix).await?;
        if descendant_statuses.is_empty() {
            return if session.has_pending_mailbox_items().await {
                Ok(WaitAgentResult::from_timed_out(/*timed_out*/ false))
            } else {
                Ok(WaitAgentResult::no_agents())
            };
        }
        send_waiting_begin(&session, &turn, call_id.clone(), &descendant_statuses).await;

        let timed_out = if session.has_pending_mailbox_items().await {
            false
        } else {
            let deadline = Instant::now() + Duration::from_millis(timeout_ms as u64);
            !wait_for_mailbox_change(&mut mailbox_seq_rx, deadline).await
        };
        let result = WaitAgentResult::from_timed_out(timed_out);
        let statuses = list_descendant_agent_statuses(&session, &turn, &descendant_prefix).await?;
        send_waiting_end(&session, &turn, call_id, statuses.clone()).await;
        reap_final_descendant_agents(&session, statuses).await;

        Ok(boxed_tool_output(result))
    }
}

impl CoreToolRuntime for Handler {
    fn matches_kind(&self, payload: &ToolPayload) -> bool {
        matches!(payload, ToolPayload::Function { .. })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WaitArgs {
    timeout_ms: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct WaitAgentResult {
    pub(crate) message: String,
    pub(crate) timed_out: bool,
}

impl WaitAgentResult {
    fn no_agents() -> Self {
        Self {
            message: "No live agents to wait for.".to_string(),
            timed_out: false,
        }
    }

    fn from_timed_out(timed_out: bool) -> Self {
        let message = if timed_out {
            "Wait timed out."
        } else {
            "Wait completed."
        };
        Self {
            message: message.to_string(),
            timed_out: outcome == WaitOutcome::TimedOut,
        }
    }
}

impl ToolOutput for WaitAgentResult {
    fn log_preview(&self) -> String {
        tool_output_json_text(self, "wait_agent")
    }

    fn success_for_logging(&self) -> bool {
        true
    }

    fn to_response_item(&self, call_id: &str, payload: &ToolPayload) -> ResponseInputItem {
        tool_output_response_item(call_id, payload, self, /*success*/ None, "wait_agent")
    }

    fn code_mode_result(&self, _payload: &ToolPayload) -> JsonValue {
        tool_output_code_mode_result(self, "wait_agent")
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WaitOutcome {
    MailboxActivity,
    Steered,
    TimedOut,
}

async fn wait_for_activity(
    activity_rx: &mut tokio::sync::watch::Receiver<InputQueueActivity>,
    pending_activity: Option<InputQueueActivity>,
    deadline: Instant,
) -> WaitOutcome {
    if let Some(activity) = pending_activity {
        return match activity {
            InputQueueActivity::Mailbox => WaitOutcome::MailboxActivity,
            InputQueueActivity::Steer => WaitOutcome::Steered,
        };
    }
    match timeout_at(deadline, activity_rx.changed()).await {
        Ok(Ok(())) => match *activity_rx.borrow_and_update() {
            InputQueueActivity::Mailbox => WaitOutcome::MailboxActivity,
            InputQueueActivity::Steer => WaitOutcome::Steered,
        },
        Ok(Err(_)) | Err(_) => WaitOutcome::TimedOut,
    }
}

fn validated_timeout_ms(
    timeout_ms: Option<i64>,
    min_timeout_ms: i64,
) -> Result<i64, FunctionCallError> {
    match timeout_ms.unwrap_or(DEFAULT_WAIT_TIMEOUT_MS) {
        ms if ms <= 0 => Err(FunctionCallError::RespondToModel(
            "timeout_ms must be greater than zero".to_owned(),
        )),
        ms => Ok(ms.clamp(min_timeout_ms, MAX_WAIT_TIMEOUT_MS)),
    }
}

fn descendant_prefix(turn: &TurnContext) -> String {
    let current_agent_path = turn
        .session_source
        .get_agent_path()
        .unwrap_or_else(AgentPath::root);
    format!("{current_agent_path}/")
}

async fn list_descendant_agent_statuses(
    session: &Session,
    turn: &TurnContext,
    descendant_prefix: &str,
) -> Result<HashMap<ThreadId, AgentStatus>, FunctionCallError> {
    let agents = session
        .services
        .agent_control
        .listed_agent_status_snapshot(&turn.session_source, None)
        .await
        .map_err(collab_spawn_error)?;
    let mut statuses = HashMap::new();
    for agent in agents {
        let Some(agent_path) = &agent.metadata.agent_path else {
            continue;
        };
        if !agent_path.as_str().starts_with(descendant_prefix) {
            continue;
        }
        statuses.insert(agent.thread_id, agent.status);
    }
    Ok(statuses)
}

async fn send_waiting_begin(
    session: &Session,
    turn: &TurnContext,
    call_id: String,
    descendant_statuses: &HashMap<ThreadId, AgentStatus>,
) {
    let mut receiver_thread_ids = descendant_statuses.keys().copied().collect::<Vec<_>>();
    receiver_thread_ids.sort_by_key(ToString::to_string);
    session
        .send_event(
            turn,
            CollabWaitingBeginEvent {
                started_at_ms: now_unix_timestamp_ms(),
                sender_thread_id: session.conversation_id,
                receiver_thread_ids,
                receiver_agents: Vec::new(),
                call_id,
            }
            .into(),
        )
        .await;
}

async fn send_waiting_end(
    session: &Session,
    turn: &TurnContext,
    call_id: String,
    statuses: HashMap<ThreadId, AgentStatus>,
) {
    let agent_statuses = build_wait_agent_statuses(&statuses, &[]);
    session
        .send_event(
            turn,
            CollabWaitingEndEvent {
                sender_thread_id: session.conversation_id,
                call_id,
                completed_at_ms: now_unix_timestamp_ms(),
                agent_statuses,
                statuses,
            }
            .into(),
        )
        .await;
}

async fn reap_final_descendant_agents(session: &Session, statuses: HashMap<ThreadId, AgentStatus>) {
    for (thread_id, status) in statuses {
        match session
            .services
            .agent_control
            .reap_terminal_agent(thread_id, &status)
            .await
        {
            Ok(_) => {}
            Err(err) => {
                tracing::warn!(
                    thread_id = %thread_id,
                    error = %err,
                    "failed to reap final descendant agent after wait_agent"
                );
            }
        }
    }
}
