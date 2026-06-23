use super::*;
use crate::agent::control::LiveAgent;
use crate::agent::control::SpawnAgentForkMode;
use crate::agent::control::SpawnAgentOptions;
use crate::agent::next_thread_spawn_depth;
use crate::agent::role::DEFAULT_ROLE_NAME;
use crate::agent::role::apply_role_to_config;
use crate::config::Config;
use crate::session::session::Session;
use crate::session::turn_context::TurnContext;
use crate::tools::handlers::multi_agents_spec::SpawnAgentToolOptions;
use crate::tools::handlers::multi_agents_spec::create_spawn_agent_tool_v2;
use crate::turn_timing::now_unix_timestamp_ms;
use codex_protocol::AgentPath;
use codex_protocol::models::ResponseItemMetadata;
use codex_protocol::protocol::Op;
use codex_protocol::protocol::SessionSource;
use codex_tools::ToolSpec;

#[derive(Default)]
pub(crate) struct Handler {
    options: SpawnAgentToolOptions,
}

impl Handler {
    pub(crate) fn new(options: SpawnAgentToolOptions) -> Self {
        Self { options }
    }
}

impl ToolExecutor<ToolInvocation> for Handler {
    fn tool_name(&self) -> ToolName {
        ToolName::plain("spawn_agent")
    }

    fn spec(&self) -> ToolSpec {
        create_spawn_agent_tool_v2(self.options.clone())
    }

    fn handle(&self, invocation: ToolInvocation) -> codex_tools::ToolExecutorFuture<'_> {
        Box::pin(async move { handle_spawn_agent(invocation).await.map(boxed_tool_output) })
    }
}

async fn handle_spawn_agent(
    invocation: ToolInvocation,
) -> Result<SpawnAgentResult, FunctionCallError> {
    let ToolInvocation {
        session,
        turn,
        payload,
        call_id,
        ..
    } = invocation;
    let arguments = function_arguments(payload)?;
    let args: SpawnAgentArgs = parse_arguments(&arguments)?;
    let fork_mode = args.fork_mode()?;
    let role_name = requested_role_name(&args);
    let prepared =
        prepare_spawn_agent(&session, &turn, &call_id, &args, role_name, &fork_mode).await?;
    let agent_path = prepared.agent_path.clone();
    let nickname = start_spawned_agent(&session, &turn, call_id, prepared, fork_mode).await?;

    let role_tag = role_name.unwrap_or(DEFAULT_ROLE_NAME);
    turn.session_telemetry.counter(
        "codex.multi_agent.spawn",
        /*inc*/ 1,
        &[("role", role_tag), ("version", "v2")],
    );

    Ok(spawn_agent_result(turn.as_ref(), agent_path, nickname))
}

impl CoreToolRuntime for Handler {
    fn matches_kind(&self, payload: &ToolPayload) -> bool {
        matches!(payload, ToolPayload::Function { .. })
    }
}

fn requested_role_name(args: &SpawnAgentArgs) -> Option<&str> {
    args.agent_type
        .as_deref()
        .map(str::trim)
        .filter(|role| !role.is_empty())
}

fn spawn_task_message(message: &str, fork_mode: &Option<SpawnAgentForkMode>) -> String {
    if fork_mode.is_none() {
        return framed_no_history_spawn_message(message);
    }

    message.to_string()
}

struct PreparedSpawn {
    config: Config,
    initial_operation: Op,
    spawn_source: SessionSource,
    agent_path: AgentPath,
    require_output: bool,
}

async fn prepare_spawn_agent(
    session: &Session,
    turn: &TurnContext,
    call_id: &str,
    args: &SpawnAgentArgs,
    role_name: Option<&str>,
    fork_mode: &Option<SpawnAgentForkMode>,
) -> Result<PreparedSpawn, FunctionCallError> {
    let message = spawn_task_message(&args.message, fork_mode);
    let initial_operation = parse_collab_input(Some(message.clone()), /*items*/ None)?;
    let child_depth = next_thread_spawn_depth(&turn.session_source);
    let config = build_spawn_config(session, turn, args, role_name, fork_mode).await?;
    let spawn_source = build_spawn_source(session, turn, args, role_name, child_depth)?;
    let agent_path = spawn_source.get_agent_path().ok_or_else(|| {
        FunctionCallError::RespondToModel(
            "spawned agent is missing a canonical task name".to_string(),
        )
    })?;
    let initial_operation =
        spawned_agent_initial_operation(initial_operation, turn, call_id, &agent_path, message);

    Ok(PreparedSpawn {
        config,
        initial_operation,
        spawn_source,
        agent_path,
        require_output: args.require_output.unwrap_or(false),
    })
}

fn build_spawn_source(
    session: &Session,
    turn: &TurnContext,
    args: &SpawnAgentArgs,
    role_name: Option<&str>,
    child_depth: i32,
) -> Result<SessionSource, FunctionCallError> {
    thread_spawn_source(
        session.thread_id,
        &turn.session_source,
        child_depth,
        role_name,
        Some(args.task_name.clone()),
    )
}

async fn start_spawned_agent(
    session: &Session,
    turn: &TurnContext,
    call_id: String,
    prepared: PreparedSpawn,
    fork_mode: Option<SpawnAgentForkMode>,
) -> Result<Option<String>, FunctionCallError> {
    let agent_path = prepared.agent_path;
    let options = spawn_agent_options(session, turn, prepared.require_output, &call_id, fork_mode);
    let spawned_agent = Box::pin(session.services.agent_control.spawn_agent_with_metadata(
        prepared.config,
        prepared.initial_operation,
        Some(prepared.spawn_source),
        options,
    ))
    .await
    .map_err(collab_spawn_error)?;
    let nickname = resolve_spawned_agent_nickname(session, &spawned_agent).await;
    session
        .send_event(
            turn,
            SubAgentActivityEvent {
                event_id: call_id,
                occurred_at_ms: now_unix_timestamp_ms(),
                agent_thread_id: spawned_agent.thread_id,
                agent_path,
                kind: SubAgentActivityKind::Started,
            }
            .into(),
        )
        .await;

    Ok(nickname)
}

async fn resolve_spawned_agent_nickname(
    session: &Session,
    spawned_agent: &LiveAgent,
) -> Option<String> {
    let agent_snapshot = session
        .services
        .agent_control
        .get_agent_config_snapshot(spawned_agent.thread_id)
        .await;
    agent_snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.session_source.get_nickname())
        .or_else(|| spawned_agent.metadata.agent_nickname.clone())
}

fn spawn_agent_options(
    session: &Session,
    turn: &TurnContext,
    require_output: bool,
    call_id: &str,
    fork_mode: Option<SpawnAgentForkMode>,
) -> SpawnAgentOptions {
    SpawnAgentOptions {
        fork_parent_spawn_call_id: fork_mode.as_ref().map(|_| call_id.to_string()),
        fork_mode,
        parent_thread_id: Some(session.thread_id),
        environments: Some(turn.environments.to_selections()),
        require_output,
    }
}

async fn build_spawn_config(
    session: &Session,
    turn: &TurnContext,
    args: &SpawnAgentArgs,
    role_name: Option<&str>,
    fork_mode: &Option<SpawnAgentForkMode>,
) -> Result<Config, FunctionCallError> {
    let mut config = build_agent_spawn_config(&session.get_base_instructions().await, turn)?;
    if let Some(service_tier) = args.service_tier.as_ref() {
        config.service_tier = Some(service_tier.clone());
    }

    apply_spawn_identity_overrides(session, turn, &mut config, args, role_name, fork_mode).await?;
    apply_spawn_agent_service_tier(
        session,
        &mut config,
        turn.config.service_tier.as_deref(),
        args.service_tier.as_deref(),
    )
    .await?;
    apply_spawn_agent_runtime_overrides(&mut config, turn)?;

    Ok(config)
}

async fn apply_spawn_identity_overrides(
    session: &Session,
    turn: &TurnContext,
    config: &mut Config,
    args: &SpawnAgentArgs,
    role_name: Option<&str>,
    fork_mode: &Option<SpawnAgentForkMode>,
) -> Result<(), FunctionCallError> {
    if matches!(fork_mode, Some(SpawnAgentForkMode::FullHistory)) {
        return reject_full_fork_spawn_overrides(
            role_name,
            args.model.as_deref(),
            args.reasoning_effort.clone(),
        );
    }

    apply_requested_spawn_agent_model_overrides(
        session,
        turn,
        config,
        args.model.as_deref(),
        args.reasoning_effort.clone(),
    )
    .await?;
    apply_role_to_config(config, role_name)
        .await
        .map_err(FunctionCallError::RespondToModel)
}

fn spawned_agent_initial_operation(
    initial_operation: Op,
    turn: &TurnContext,
    call_id: &str,
    new_agent_path: &AgentPath,
    message: String,
) -> Op {
    match initial_operation {
        Op::UserInput { items, .. } if items.iter().all(is_text_input) => {
            let author = turn
                .session_source
                .get_agent_path()
                .unwrap_or_else(AgentPath::root);
            let mut communication =
                communication_from_tool_message(author, new_agent_path.clone(), message);
            communication
                .metadata
                .get_or_insert_with(ResponseItemMetadata::default)
                .source_call_id = Some(call_id.to_string());
            Op::InterAgentCommunication { communication }
        }
        initial_operation => initial_operation,
    }
}

fn is_text_input(item: &UserInput) -> bool {
    matches!(item, UserInput::Text { .. })
}

fn spawn_agent_result(
    turn: &TurnContext,
    new_agent_path: AgentPath,
    nickname: Option<String>,
) -> SpawnAgentResult {
    let task_name = String::from(new_agent_path);
    if turn.config.multi_agent_v2.hide_spawn_agent_metadata {
        SpawnAgentResult::HiddenMetadata { task_name }
    } else {
        SpawnAgentResult::WithNickname {
            task_name,
            nickname,
        }
    }
}

fn framed_no_history_spawn_message(message: &str) -> String {
    format!(
        "## Spawned Agent Task\n\n{message}\n\n## Execution Requirement\n\nDo not answer by only acknowledging repository bootstrapping, rules, or AGENTS.md context. Execute the requested work and report concrete evidence."
    )
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpawnAgentArgs {
    message: String,
    task_name: String,
    agent_type: Option<String>,
    model: Option<String>,
    reasoning_effort: Option<ReasoningEffort>,
    service_tier: Option<String>,
    history_scope: Option<String>,
    fork_turns: Option<String>,
    fork_context: Option<bool>,
    require_output: Option<bool>,
}

impl SpawnAgentArgs {
    fn fork_mode(&self) -> Result<Option<SpawnAgentForkMode>, FunctionCallError> {
        if self.fork_context.is_some() {
            return Err(FunctionCallError::RespondToModel(
                "fork_context is not supported in MultiAgentV2; use fork_turns instead".to_string(),
            ));
        }

        if self.history_scope.is_some() && self.fork_turns.is_some() {
            return Err(FunctionCallError::RespondToModel(
                "Use history_scope or fork_turns, not both".to_string(),
            ));
        }

        let history_scope = self.history_scope.as_deref();
        let field_name = if history_scope.is_some() {
            "history_scope"
        } else {
            "fork_turns"
        };
        let scope = history_scope
            .or(self.fork_turns.as_deref())
            .map(str::trim)
            .filter(|scope| !scope.is_empty())
            .unwrap_or("all");

        if scope.eq_ignore_ascii_case("none") {
            return Ok(None);
        }
        if scope.eq_ignore_ascii_case("all") {
            return Ok(Some(SpawnAgentForkMode::FullHistory));
        }

        let invalid_scope = || {
            FunctionCallError::RespondToModel(format!(
                "{field_name} must be `none`, `all`, or a positive integer string"
            ))
        };
        let last_n_turns = scope.parse::<usize>().map_err(|_| invalid_scope())?;
        if last_n_turns == 0 {
            return Err(invalid_scope());
        }

        Ok(Some(SpawnAgentForkMode::LastNTurns(last_n_turns)))
    }
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub(crate) enum SpawnAgentResult {
    WithNickname {
        task_name: String,
        nickname: Option<String>,
    },
    HiddenMetadata {
        task_name: String,
    },
}

impl ToolOutput for SpawnAgentResult {
    fn log_preview(&self) -> String {
        tool_output_json_text(self, "spawn_agent")
    }

    fn success_for_logging(&self) -> bool {
        true
    }

    fn to_response_item(&self, call_id: &str, payload: &ToolPayload) -> ResponseInputItem {
        tool_output_response_item(call_id, payload, self, Some(true), "spawn_agent")
    }

    fn code_mode_result(&self, _payload: &ToolPayload) -> JsonValue {
        tool_output_code_mode_result(self, "spawn_agent")
    }
}
