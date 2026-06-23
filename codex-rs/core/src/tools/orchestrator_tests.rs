use super::*;
use crate::session::tests::make_session_and_context;
use crate::session::turn_context::TurnContext;
use crate::tools::sandboxing::Approvable;
use crate::tools::sandboxing::Sandboxable;
use crate::tools::sandboxing::ToolRuntime;
use codex_config::types::ApprovalsReviewer;
use codex_protocol::protocol::ReviewDecision;
use codex_sandboxing::SandboxablePreference;
use futures::future::BoxFuture;
use pretty_assertions::assert_eq;
use std::sync::Arc;

#[derive(Default)]
struct CountingRuntime {
    requirement: Option<ExecApprovalRequirement>,
    approval_calls: usize,
    run_calls: usize,
}

impl Approvable<()> for CountingRuntime {
    type ApprovalKey = &'static str;

    fn approval_keys(&self, _req: &()) -> Vec<Self::ApprovalKey> {
        vec!["counting-runtime"]
    }

    fn exec_approval_requirement(&self, _req: &()) -> Option<ExecApprovalRequirement> {
        self.requirement.clone()
    }

    fn start_approval_async<'a>(
        &'a mut self,
        _req: &'a (),
        _ctx: ApprovalCtx<'a>,
    ) -> BoxFuture<'a, ReviewDecision> {
        Box::pin(async move {
            self.approval_calls += 1;
            ReviewDecision::Approved
        })
    }
}

impl Sandboxable for CountingRuntime {
    fn sandbox_preference(&self) -> SandboxablePreference {
        SandboxablePreference::Auto
    }
}

impl ToolRuntime<(), ()> for CountingRuntime {
    async fn run(
        &mut self,
        _req: &(),
        _attempt: &SandboxAttempt<'_>,
        _ctx: &ToolCtx,
    ) -> Result<(), ToolError> {
        self.run_calls += 1;
        Ok(())
    }
}

async fn make_auto_review_tool_context() -> (
    Arc<crate::session::session::Session>,
    Arc<TurnContext>,
    ToolCtx,
) {
    let (session, mut turn) = make_session_and_context().await;
    let mut config = (*turn.config).clone();
    config.approvals_reviewer = ApprovalsReviewer::AutoReview;
    turn.config = Arc::new(config);

    let session = Arc::new(session);
    let turn = Arc::new(turn);
    let tool_ctx = ToolCtx {
        session: Arc::clone(&session),
        turn: Arc::clone(&turn),
        call_id: "call-approval-skip".to_string(),
        tool_name: codex_tools::ToolName::plain("counting_runtime"),
    };
    (session, turn, tool_ctx)
}

#[tokio::test]
async fn pre_tool_use_approved_skip_does_not_run_llm_reviewer() {
    let (_session, turn, tool_ctx) = make_auto_review_tool_context().await;
    let mut tool = CountingRuntime {
        requirement: Some(ExecApprovalRequirement::Skip {
            bypass_sandbox: true,
            proposed_execpolicy_amendment: None,
            pre_approved: true,
        }),
        ..Default::default()
    };

    let result = ToolOrchestrator::new()
        .run(&mut tool, &(), &tool_ctx, &turn, AskForApproval::OnRequest)
        .await;

    assert!(result.is_ok());
    assert_eq!((tool.approval_calls, tool.run_calls), (0, 1));
}

#[tokio::test]
async fn explicit_policy_skip_does_not_run_llm_reviewer() {
    let (_session, turn, tool_ctx) = make_auto_review_tool_context().await;
    let mut tool = CountingRuntime {
        requirement: Some(ExecApprovalRequirement::Skip {
            bypass_sandbox: true,
            proposed_execpolicy_amendment: None,
            pre_approved: false,
        }),
        ..Default::default()
    };

    let result = ToolOrchestrator::new()
        .run(&mut tool, &(), &tool_ctx, &turn, AskForApproval::OnRequest)
        .await;

    assert!(result.is_ok());
    assert_eq!((tool.approval_calls, tool.run_calls), (0, 1));
}

#[tokio::test]
async fn auto_approve_policy_skip_does_not_run_llm_reviewer() {
    let (_session, turn, tool_ctx) = make_auto_review_tool_context().await;
    let mut tool = CountingRuntime::default();

    let result = ToolOrchestrator::new()
        .run(
            &mut tool,
            &(),
            &tool_ctx,
            &turn,
            AskForApproval::AutoApprove,
        )
        .await;

    assert!(result.is_ok());
    assert_eq!((tool.approval_calls, tool.run_calls), (0, 1));
}

#[tokio::test]
async fn cached_session_approval_does_not_run_llm_reviewer() {
    let (session, turn, tool_ctx) = make_auto_review_tool_context().await;
    session
        .services
        .tool_approvals
        .lock()
        .await
        .put("counting-runtime", ReviewDecision::ApprovedForSession);
    let mut tool = CountingRuntime {
        requirement: Some(ExecApprovalRequirement::NeedsApproval {
            reason: Some("requires approval".to_string()),
            proposed_execpolicy_amendment: None,
        }),
        ..Default::default()
    };

    let result = ToolOrchestrator::new()
        .run(&mut tool, &(), &tool_ctx, &turn, AskForApproval::OnRequest)
        .await;

    assert!(result.is_ok());
    assert_eq!((tool.approval_calls, tool.run_calls), (0, 1));
}
