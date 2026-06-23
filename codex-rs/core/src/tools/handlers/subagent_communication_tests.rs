use super::*;
use crate::ThreadManager;
use crate::session::tests::make_session_and_context;
use crate::session::tests::make_session_and_context_with_rx;
use crate::tools::context::ToolCallSource;
use crate::tools::context::ToolOutput;
use crate::tools::handlers::multi_agents_v2::SpawnAgentHandler as SpawnAgentHandlerV2;
use crate::tools::handlers::multi_agents_v2::WaitAgentHandler as WaitAgentHandlerV2;
use crate::turn_diff_tracker::TurnDiffTracker;
use codex_features::Feature;
use codex_login::CodexAuth;
use codex_model_provider_info::built_in_model_providers;
use codex_protocol::models::FunctionCallOutputBody;
use codex_protocol::protocol::Event;
use codex_protocol::protocol::EventMsg;
use codex_protocol::protocol::Op;
use pretty_assertions::assert_eq;
use serde_json::json;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

fn function_payload(args: serde_json::Value) -> ToolPayload {
    ToolPayload::Function {
        arguments: args.to_string(),
    }
}

fn thread_manager() -> ThreadManager {
    ThreadManager::with_models_provider_for_tests(
        CodexAuth::from_api_key("dummy"),
        built_in_model_providers(/*openai_base_url*/ None)["openai"].clone(),
    )
}

fn set_turn_config(turn: &mut TurnContext, config: crate::config::Config) {
    turn.multi_agent_version = config.multi_agent_version_from_features();
    turn.config = Arc::new(config);
}

fn invocation(
    session: Arc<Session>,
    turn: Arc<TurnContext>,
    tool_name: &str,
    payload: ToolPayload,
) -> ToolInvocation {
    ToolInvocation {
        pre_tool_use_approved: false,
        pre_tool_use_approval_required: false,
        session,
        turn,
        cancellation_token: CancellationToken::new(),
        tracker: Arc::new(Mutex::new(TurnDiffTracker::default())),
        call_id: "call-1".to_string(),
        tool_name: ToolName::plain(tool_name),
        source: ToolCallSource::Direct,
        payload,
    }
}

fn expect_text_output<T>(output: T) -> (String, Option<bool>)
where
    T: ToolOutput,
{
    let response = output.to_response_item(
        "call-1",
        &ToolPayload::Function {
            arguments: "{}".to_string(),
        },
    );
    match response {
        ResponseInputItem::FunctionCallOutput { output, .. }
        | ResponseInputItem::CustomToolCallOutput { output, .. } => {
            let content = match output.body {
                FunctionCallOutputBody::Text(text) => text,
                FunctionCallOutputBody::ContentItems(items) => {
                    codex_protocol::models::function_call_output_content_items_to_text(&items)
                        .unwrap_or_default()
                }
            };
            (content, output.success)
        }
        other => panic!("expected function output, got {other:?}"),
    }
}

async fn drain_events(rx_event: &async_channel::Receiver<Event>) -> Vec<Event> {
    tokio::task::yield_now().await;
    let mut events = Vec::new();
    while let Ok(event) = rx_event.try_recv() {
        events.push(event);
    }
    events
}

#[tokio::test]
async fn multi_agent_v2_wait_agent_reports_nested_descendant_statuses() {
    let (mut session, mut turn, rx_event) = make_session_and_context_with_rx().await;
    let manager = thread_manager();
    let root = manager
        .start_thread((*turn.config).clone())
        .await
        .expect("root thread should start");
    let session_mut = Arc::get_mut(&mut session).expect("session should not be shared yet");
    session_mut.services.agent_control = manager.agent_control();
    session_mut.thread_id = root.thread_id;
    let mut config = (*turn.config).clone();
    config
        .features
        .enable(Feature::MultiAgentV2)
        .expect("test config should allow feature update");
    config.multi_agent_v2.min_wait_timeout_ms = 0;
    config.multi_agent_v2.max_wait_timeout_ms = 10;
    config.multi_agent_v2.default_wait_timeout_ms = 0;
    set_turn_config(
        Arc::get_mut(&mut turn).expect("turn should not be shared yet"),
        config,
    );

    SpawnAgentHandlerV2::default()
        .handle(invocation(
            session.clone(),
            turn.clone(),
            "spawn_agent",
            function_payload(json!({
                "message": "inspect this repo",
                "task_name": "worker"
            })),
        ))
        .await
        .expect("worker spawn should succeed");
    let worker_id = session
        .services
        .agent_control
        .resolve_agent_reference(session.thread_id, &turn.session_source, "worker")
        .await
        .expect("worker path should resolve");
    let worker_thread = manager
        .get_thread(worker_id)
        .await
        .expect("worker thread should be resident");
    let worker_session = worker_thread.codex.session.clone();
    SpawnAgentHandlerV2::default()
        .handle(invocation(
            worker_session.clone(),
            worker_session.new_default_turn().await,
            "spawn_agent",
            function_payload(json!({
                "message": "inspect nested task",
                "task_name": "child"
            })),
        ))
        .await
        .expect("child spawn should succeed");
    let child_id = session
        .services
        .agent_control
        .resolve_agent_reference(session.thread_id, &turn.session_source, "worker/child")
        .await
        .expect("child path should resolve");

    let output = WaitAgentHandlerV2::default()
        .handle(invocation(
            session.clone(),
            turn.clone(),
            "wait_agent",
            function_payload(json!({"timeout_ms": 0})),
        ))
        .await
        .expect("wait_agent should succeed");
    let (content, success) = expect_text_output(output);
    let result: crate::tools::handlers::multi_agents_v2::wait::WaitAgentResult =
        serde_json::from_str(&content).expect("wait_agent result should be json");
    assert_eq!(
        result,
        crate::tools::handlers::multi_agents_v2::wait::WaitAgentResult {
            message: "Wait timed out.".to_string(),
            timed_out: true,
            ..Default::default()
        }
    );
    assert_eq!(success, None);

    let events = drain_events(&rx_event).await;
    let begin = events
        .iter()
        .find_map(|event| match &event.msg {
            EventMsg::CollabWaitingBegin(begin) => Some(begin),
            _ => None,
        })
        .expect("wait begin event should be emitted");
    assert!(begin.receiver_thread_ids.contains(&worker_id));
    assert!(begin.receiver_thread_ids.contains(&child_id));

    let end = events
        .iter()
        .find_map(|event| match &event.msg {
            EventMsg::CollabWaitingEnd(end) => Some(end),
            _ => None,
        })
        .expect("wait end event should be emitted");
    assert!(end.statuses.contains_key(&worker_id));
    assert!(end.statuses.contains_key(&child_id));
}

#[tokio::test]
async fn multi_agent_v2_spawn_agent_delivers_initial_task_exactly_once() {
    let (mut session, mut turn) = make_session_and_context().await;
    let manager = thread_manager();
    let root = manager
        .start_thread((*turn.config).clone())
        .await
        .expect("root thread should start");
    session.services.agent_control = manager.agent_control();
    session.thread_id = root.thread_id;
    let mut config = (*turn.config).clone();
    config
        .features
        .enable(Feature::MultiAgentV2)
        .expect("test config should allow feature update");
    set_turn_config(&mut turn, config);
    let session = Arc::new(session);
    let turn = Arc::new(turn);

    SpawnAgentHandlerV2::default()
        .handle(invocation(
            session.clone(),
            turn.clone(),
            "spawn_agent",
            function_payload(json!({
                "message": "inspect this repo",
                "task_name": "worker"
            })),
        ))
        .await
        .expect("spawn_agent should succeed");
    let worker_id = session
        .services
        .agent_control
        .resolve_agent_reference(session.thread_id, &turn.session_source, "worker")
        .await
        .expect("worker path should resolve");
    let initial_task_ops = manager
        .captured_ops()
        .into_iter()
        .filter(|(thread_id, op)| {
            *thread_id == worker_id
                && matches!(
                    op,
                    Op::InterAgentCommunication { communication }
                        if communication.encrypted_content.as_deref() == Some("inspect this repo")
                            && communication.trigger_turn
                            && communication
                                .metadata
                                .as_ref()
                                .and_then(|metadata| metadata.source_call_id.as_deref())
                                == Some("call-1")
                )
        })
        .collect::<Vec<_>>();
    assert_eq!(initial_task_ops.len(), 1);
}
