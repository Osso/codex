use super::*;
use crate::agent::control::ListedAgent;
use crate::agent::status::is_final;
use crate::session::InputQueueActivity;
use crate::session::session::Session;
use crate::session::turn_context::TurnContext;
use crate::tools::handlers::multi_agents_spec::WaitAgentTimeoutOptions;
use crate::tools::handlers::multi_agents_spec::create_wait_agent_tool_v2;
use crate::turn_timing::now_unix_timestamp_ms;
use codex_protocol::ThreadId;
use codex_tools::ToolSpec;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::sync::Arc;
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
        let timeout_ms = resolve_timeout_ms(&turn, args.timeout_ms)?;

        session
            .services
            .agent_control
            .register_session_root(session.thread_id, turn.parent_thread_id);

        // Report the caller's live descendant agents and their statuses to the
        // waiting events, and short-circuit when there is nothing to wait for.
        let descendant_statuses = descendant_agent_statuses(&session).await;
        if descendant_statuses.is_empty() {
            return Ok(boxed_tool_output(WaitAgentResult::no_agents()));
        }

        let (mut activity_rx, pending_activity) = subscribe_activity(&session, &turn).await;
        emit_wait_begin(&session, &turn, &call_id, &descendant_statuses).await;
        let deadline = Instant::now() + Duration::from_millis(timeout_ms as u64);
        let outcome = wait_for_activity(&mut activity_rx, pending_activity, deadline).await;
        let changed_senders = if outcome == WaitOutcome::MailboxActivity {
            session.input_queue.pending_mailbox_authors().await
        } else {
            Vec::new()
        };
        let statuses = descendant_agent_statuses(&session).await;
        let result =
            build_wait_agent_result(&session, &turn, outcome, changed_senders, &statuses).await;
        emit_wait_end(&session, &turn, call_id, statuses.clone()).await;
        spawn_final_descendant_reap(session, statuses);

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

fn resolve_timeout_ms(
    turn: &TurnContext,
    requested: Option<i64>,
) -> Result<i64, FunctionCallError> {
    let min_timeout_ms = turn.config.multi_agent_v2.min_wait_timeout_ms;
    let max_timeout_ms = turn.config.multi_agent_v2.max_wait_timeout_ms;
    let default_timeout_ms = turn.config.multi_agent_v2.default_wait_timeout_ms;
    match requested {
        Some(ms) if ms < min_timeout_ms => Err(FunctionCallError::RespondToModel(format!(
            "timeout_ms must be at least {min_timeout_ms}"
        ))),
        Some(ms) if ms > max_timeout_ms => Err(FunctionCallError::RespondToModel(format!(
            "timeout_ms must be at most {max_timeout_ms}"
        ))),
        Some(ms) => Ok(ms),
        None => Ok(default_timeout_ms),
    }
}

async fn subscribe_activity(
    session: &Session,
    turn: &TurnContext,
) -> (
    tokio::sync::watch::Receiver<InputQueueActivity>,
    Option<InputQueueActivity>,
) {
    let turn_state = session
        .input_queue
        .turn_state_for_sub_id(&session.active_turn, &turn.sub_id)
        .await;
    session
        .input_queue
        .subscribe_activity(turn_state.as_deref())
        .await
}

async fn emit_wait_begin(
    session: &Session,
    turn: &TurnContext,
    call_id: &str,
    descendant_statuses: &HashMap<ThreadId, AgentStatus>,
) {
    let mut receiver_thread_ids = descendant_statuses.keys().copied().collect::<Vec<_>>();
    receiver_thread_ids.sort_by_key(ToString::to_string);
    session
        .send_event(
            turn,
            CollabWaitingBeginEvent {
                started_at_ms: now_unix_timestamp_ms(),
                sender_thread_id: session.thread_id,
                receiver_thread_ids,
                receiver_agents: Vec::new(),
                call_id: call_id.to_string(),
            }
            .into(),
        )
        .await;
}

async fn build_wait_agent_result(
    session: &Session,
    turn: &TurnContext,
    outcome: WaitOutcome,
    changed_senders: Vec<AgentPath>,
    statuses: &HashMap<ThreadId, AgentStatus>,
) -> WaitAgentResult {
    let listed_agents = session
        .services
        .agent_control
        .list_agents(&turn.session_source, /*path_prefix*/ None)
        .await
        .unwrap_or_default();
    let warnings = completion_warnings(&listed_agents);
    WaitAgentResult::from_outcome(outcome, changed_senders, statuses, warnings)
}

async fn emit_wait_end(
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
                sender_thread_id: session.thread_id,
                call_id,
                completed_at_ms: now_unix_timestamp_ms(),
                agent_statuses,
                statuses,
            }
            .into(),
        )
        .await;
}

#[derive(Debug, Default, Deserialize, Serialize, Eq)]
pub(crate) struct WaitAgentResult {
    pub(crate) message: String,
    pub(crate) timed_out: bool,
    #[serde(default)]
    pub(crate) changed_senders: Vec<AgentPath>,
    #[serde(default)]
    pub(crate) descendant_status_counts: BTreeMap<String, usize>,
    #[serde(default)]
    pub(crate) all_descendants_final: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) warnings: Vec<String>,
}

impl PartialEq for WaitAgentResult {
    fn eq(&self, other: &Self) -> bool {
        self.message == other.message && self.timed_out == other.timed_out
    }
}

impl WaitAgentResult {
    fn no_agents() -> Self {
        Self {
            message: "No live agents to wait for.".to_string(),
            timed_out: false,
            changed_senders: Vec::new(),
            descendant_status_counts: BTreeMap::new(),
            all_descendants_final: true,
            warnings: Vec::new(),
        }
    }

    fn from_outcome(
        outcome: WaitOutcome,
        changed_senders: Vec<AgentPath>,
        statuses: &HashMap<ThreadId, AgentStatus>,
        warnings: Vec<String>,
    ) -> Self {
        let message = match outcome {
            WaitOutcome::MailboxActivity => "Wait completed.",
            WaitOutcome::Steered => "Wait interrupted by new input.",
            WaitOutcome::TimedOut => "Wait timed out.",
        };
        Self {
            message: message.to_string(),
            timed_out: outcome == WaitOutcome::TimedOut,
            changed_senders,
            descendant_status_counts: count_statuses(statuses),
            all_descendants_final: statuses.values().all(is_final),
            warnings,
        }
    }
}

fn completion_warnings(agents: &[ListedAgent]) -> Vec<String> {
    agents
        .iter()
        .filter_map(completion_warning)
        .collect::<Vec<_>>()
}

fn completion_warning(agent: &ListedAgent) -> Option<String> {
    let AgentStatus::Completed(message) = &agent.agent_status else {
        return None;
    };
    let task = agent.last_task_message.as_deref()?;
    let answer = message.as_deref().unwrap_or_default();
    if !asks_for_evidence(task) || !is_empty_or_generic_answer(answer) {
        return None;
    }
    Some(format!(
        "Agent {} completed with no concrete evidence for a task that asked for evidence.",
        agent.agent_name
    ))
}

fn asks_for_evidence(task: &str) -> bool {
    let task = task.to_ascii_lowercase();
    ["evidence", "verify", "test", "run", "command", "prove"]
        .iter()
        .any(|needle| task.contains(needle))
}

fn is_empty_or_generic_answer(answer: &str) -> bool {
    let normalized = answer
        .trim()
        .trim_matches(|ch: char| ch.is_ascii_punctuation())
        .to_ascii_lowercase();
    normalized.is_empty()
        || matches!(
            normalized.as_str(),
            "done" | "complete" | "completed" | "ok" | "okay" | "acknowledged" | "sure"
        )
}

fn count_statuses(statuses: &HashMap<ThreadId, AgentStatus>) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for status in statuses.values() {
        *counts.entry(status_label(status).to_string()).or_insert(0) += 1;
    }
    counts
}

fn status_label(status: &AgentStatus) -> &'static str {
    match status {
        AgentStatus::PendingInit => "pending_init",
        AgentStatus::Running => "running",
        AgentStatus::Interrupted => "interrupted",
        AgentStatus::Completed(_) => "completed",
        AgentStatus::Errored(_) => "errored",
        AgentStatus::Shutdown => "shutdown",
        AgentStatus::NotFound => "not_found",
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

/// Collect the statuses of the caller's live descendant agents, keyed by
/// thread id. The caller's own thread is excluded.
async fn descendant_agent_statuses(session: &Session) -> HashMap<ThreadId, AgentStatus> {
    let agent_control = &session.services.agent_control;
    let subtree = agent_control
        .list_live_agent_subtree_thread_ids(session.thread_id)
        .await
        .unwrap_or_default();
    let mut statuses = HashMap::new();
    for thread_id in subtree {
        if thread_id == session.thread_id {
            continue;
        }
        statuses.insert(thread_id, agent_control.get_status(thread_id).await);
    }
    statuses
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

fn spawn_final_descendant_reap(session: Arc<Session>, statuses: HashMap<ThreadId, AgentStatus>) {
    // Child shutdown can block; wait_agent should return once waiting is done.
    let _reap_task = tokio::spawn(async move {
        reap_final_descendant_agents(&session, statuses).await;
    });
}

async fn reap_final_descendant_agents(session: &Session, statuses: HashMap<ThreadId, AgentStatus>) {
    for (thread_id, status) in statuses {
        if !is_final(&status) {
            continue;
        }

        if let Err(err) = session
            .services
            .agent_control
            .shutdown_live_agent(thread_id)
            .await
        {
            tracing::warn!(
                thread_id = %thread_id,
                error = %err,
                "failed to reap final descendant agent after wait_agent"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::completion_warnings;
    use crate::agent::AgentStatus;
    use crate::agent::control::ListedAgent;
    use pretty_assertions::assert_eq;

    #[test]
    fn warns_when_completed_agent_returns_no_evidence_for_evidence_task() {
        let agents = vec![ListedAgent {
            agent_name: "/worker".to_string(),
            agent_status: AgentStatus::Completed(Some("Done".to_string())),
            last_task_message: Some("Run tests and provide evidence.".to_string()),
        }];

        assert_eq!(
            completion_warnings(&agents),
            vec![
                "Agent /worker completed with no concrete evidence for a task that asked for evidence."
                    .to_string()
            ]
        );
    }

    #[test]
    fn does_not_warn_when_completed_agent_returns_concrete_evidence() {
        let agents = vec![ListedAgent {
            agent_name: "/worker".to_string(),
            agent_status: AgentStatus::Completed(Some(
                "PASS: `just test -p codex-core foo` passed.".to_string(),
            )),
            last_task_message: Some("Run tests and provide evidence.".to_string()),
        }];

        assert_eq!(completion_warnings(&agents), Vec::<String>::new());
    }

    #[test]
    fn does_not_warn_for_generic_answer_when_task_did_not_request_evidence() {
        let agents = vec![ListedAgent {
            agent_name: "/worker".to_string(),
            agent_status: AgentStatus::Completed(Some("Done".to_string())),
            last_task_message: Some("Summarize the approach.".to_string()),
        }];

        assert_eq!(completion_warnings(&agents), Vec::<String>::new());
    }
}
