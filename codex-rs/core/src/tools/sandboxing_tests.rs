use super::*;
use crate::sandboxing::SandboxPermissions;
use crate::session::tests::make_session_and_context;
use crate::tools::hook_names::HookToolName;
use codex_protocol::config_types::SandboxMode;
use codex_protocol::permissions::FileSystemAccessMode;
use codex_protocol::permissions::FileSystemPath;
use codex_protocol::permissions::FileSystemSandboxEntry;
use codex_protocol::protocol::GranularApprovalConfig;
use pretty_assertions::assert_eq;
use serde_json::json;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn bash_permission_request_payload_omits_missing_description() {
    assert_eq!(
        PermissionRequestPayload::bash("echo hi".to_string(), /*description*/ None),
        PermissionRequestPayload {
            tool_name: HookToolName::bash(),
            tool_input: json!({ "command": "echo hi" }),
        }
    );
}

#[test]
fn bash_permission_request_payload_includes_description_when_present() {
    assert_eq!(
        PermissionRequestPayload::bash(
            "echo hi".to_string(),
            Some("network-access example.com".to_string()),
        ),
        PermissionRequestPayload {
            tool_name: HookToolName::bash(),
            tool_input: json!({
                "command": "echo hi",
                "description": "network-access example.com",
            }),
        }
    );
}

#[test]
fn external_sandbox_skips_exec_approval_on_request() {
    assert_eq!(
        default_exec_approval_requirement(
            AskForApproval::OnRequest,
            &FileSystemSandboxPolicy::external_sandbox(),
        ),
        ExecApprovalRequirement::Skip {
            pre_approved: false,
            bypass_sandbox: false,
            proposed_execpolicy_amendment: None,
            pre_approved: false,
        }
    );
}

#[test]
fn restricted_sandbox_requires_exec_approval_on_request() {
    assert_eq!(
        default_exec_approval_requirement(
            AskForApproval::OnRequest,
            &FileSystemSandboxPolicy::default()
        ),
        ExecApprovalRequirement::NeedsApproval {
            reason: None,
            proposed_execpolicy_amendment: None,
        }
    );
}

#[test]
fn visible_approval_modes_follow_sandbox_matrix() {
    for (sandbox_mode, approval_mode, expected) in [
        (
            SandboxMode::ReadOnly,
            ApprovalModeForSandbox::AskMe,
            SandboxApprovalDecision::AskUser,
        ),
        (
            SandboxMode::ReadOnly,
            ApprovalModeForSandbox::LlmApproved,
            SandboxApprovalDecision::AskLlm,
        ),
        (
            SandboxMode::ReadOnly,
            ApprovalModeForSandbox::NeverAskDeny,
            SandboxApprovalDecision::Reject,
        ),
        (
            SandboxMode::ReadOnly,
            ApprovalModeForSandbox::AutoApprove,
            SandboxApprovalDecision::Approved,
        ),
        (
            SandboxMode::WorkspaceWrite,
            ApprovalModeForSandbox::AskMe,
            SandboxApprovalDecision::AskUser,
        ),
        (
            SandboxMode::WorkspaceWrite,
            ApprovalModeForSandbox::LlmApproved,
            SandboxApprovalDecision::AskLlm,
        ),
        (
            SandboxMode::WorkspaceWrite,
            ApprovalModeForSandbox::NeverAskDeny,
            SandboxApprovalDecision::Reject,
        ),
        (
            SandboxMode::WorkspaceWrite,
            ApprovalModeForSandbox::AutoApprove,
            SandboxApprovalDecision::Approved,
        ),
        (
            SandboxMode::DangerFullAccess,
            ApprovalModeForSandbox::AskMe,
            SandboxApprovalDecision::AskUser,
        ),
        (
            SandboxMode::DangerFullAccess,
            ApprovalModeForSandbox::LlmApproved,
            SandboxApprovalDecision::AskLlm,
        ),
        (
            SandboxMode::DangerFullAccess,
            ApprovalModeForSandbox::NeverAskDeny,
            SandboxApprovalDecision::Reject,
        ),
        (
            SandboxMode::DangerFullAccess,
            ApprovalModeForSandbox::AutoApprove,
            SandboxApprovalDecision::Approved,
        ),
    ] {
        assert_eq!(
            approval_decision_for_sandbox_mode(sandbox_mode, approval_mode),
            expected,
            "{sandbox_mode:?} x {approval_mode:?}"
        );
    }
}

#[test]
fn default_exec_approval_requirement_uses_visible_sandbox_matrix() {
    let sandbox_policy = FileSystemSandboxPolicy::from(&SandboxPolicy::DangerFullAccess);

    assert_eq!(
        default_exec_approval_requirement(AskForApproval::OnRequest, &sandbox_policy),
        ExecApprovalRequirement::NeedsApproval {
            reason: None,
            proposed_execpolicy_amendment: None,
        }
    );
    assert_eq!(
        default_exec_approval_requirement(AskForApproval::Never, &sandbox_policy),
        ExecApprovalRequirement::Forbidden {
            reason: "approval policy is Never".to_string(),
        }
    );
    assert_eq!(
        default_exec_approval_requirement(AskForApproval::AutoApprove, &sandbox_policy),
        ExecApprovalRequirement::Skip {
            bypass_sandbox: false,
            proposed_execpolicy_amendment: None,
            pre_approved: true,
        }
    );
}

#[test]
fn default_exec_approval_requirement_rejects_sandbox_prompt_when_granular_disables_it() {
    let policy = AskForApproval::Granular(GranularApprovalConfig {
        sandbox_approval: false,
        rules: true,
        skill_approval: true,
        request_permissions: true,
        mcp_elicitations: true,
    });

    let requirement =
        default_exec_approval_requirement(policy, &FileSystemSandboxPolicy::default());

    assert_eq!(
        requirement,
        ExecApprovalRequirement::Forbidden {
            reason: "approval policy disallowed sandbox approval prompt".to_string(),
        }
    );
}

#[test]
fn default_exec_approval_requirement_keeps_prompt_when_granular_allows_sandbox_approval() {
    let policy = AskForApproval::Granular(GranularApprovalConfig {
        sandbox_approval: true,
        rules: false,
        skill_approval: true,
        request_permissions: true,
        mcp_elicitations: false,
    });

    let requirement =
        default_exec_approval_requirement(policy, &FileSystemSandboxPolicy::default());

    assert_eq!(
        requirement,
        ExecApprovalRequirement::NeedsApproval {
            reason: None,
            proposed_execpolicy_amendment: None,
        }
    );
}

#[test]
fn pre_tool_use_approval_skips_exec_approval_prompt() {
    let requirement = ExecApprovalRequirement::NeedsApproval {
        reason: Some("requires approval".to_string()),
        proposed_execpolicy_amendment: None,
    };

    assert_eq!(
        apply_pre_tool_use_approval(
            requirement,
            /*approved*/ true,
            /*approval_required*/ false
        ),
        ExecApprovalRequirement::Skip {
            bypass_sandbox: false,
            proposed_execpolicy_amendment: None,
            pre_approved: true,
        }
    );
}

#[test]
fn missing_pre_tool_use_approval_preserves_exec_approval_prompt() {
    let requirement = ExecApprovalRequirement::NeedsApproval {
        reason: Some("requires approval".to_string()),
        proposed_execpolicy_amendment: None,
    };

    assert_eq!(
        apply_pre_tool_use_approval(
            requirement.clone(),
            /*approved*/ false,
            /*approval_required*/ false
        ),
        requirement
    );
}

#[test]
fn pre_tool_use_ask_forces_exec_approval_prompt() {
    let requirement = ExecApprovalRequirement::Skip {
        bypass_sandbox: false,
        proposed_execpolicy_amendment: None,
        pre_approved: false,
    };

    assert_eq!(
        apply_pre_tool_use_approval(
            requirement,
            /*approved*/ false,
            /*approval_required*/ true
        ),
        ExecApprovalRequirement::NeedsApproval {
            reason: Some("PreToolUse hook requested approval".to_string()),
            proposed_execpolicy_amendment: None,
        }
    );
}

#[test]
fn additional_permissions_allow_bypass_sandbox_first_attempt_when_execpolicy_skips() {
    assert_eq!(
        sandbox_override_for_first_attempt(
            SandboxPermissions::WithAdditionalPermissions,
            &ExecApprovalRequirement::Skip {
                pre_approved: false,
                bypass_sandbox: true,
                proposed_execpolicy_amendment: None,
                pre_approved: false,
            },
            &FileSystemSandboxPolicy::default(),
        ),
        SandboxOverride::BypassSandboxFirstAttempt
    );
}

#[test]
fn guardian_bypasses_sandbox_for_explicit_escalation_on_first_attempt() {
    assert_eq!(
        sandbox_override_for_first_attempt(
            SandboxPermissions::RequireEscalated,
            &ExecApprovalRequirement::Skip {
                pre_approved: false,
                bypass_sandbox: false,
                proposed_execpolicy_amendment: None,
                pre_approved: false,
            },
            &FileSystemSandboxPolicy::default(),
        ),
        SandboxOverride::BypassSandboxFirstAttempt
    );
}

#[test]
fn deny_read_blocks_explicit_escalation_and_policy_bypass() {
    let file_system_policy = FileSystemSandboxPolicy::restricted(vec![FileSystemSandboxEntry {
        path: FileSystemPath::GlobPattern {
            pattern: "**/*.env".to_string(),
        },
        access: FileSystemAccessMode::Deny,
    }]);

    assert_eq!(
        sandbox_override_for_first_attempt(
            SandboxPermissions::RequireEscalated,
            &ExecApprovalRequirement::Skip {
                pre_approved: false,
                bypass_sandbox: false,
                proposed_execpolicy_amendment: None,
                pre_approved: false,
            },
            &file_system_policy,
        ),
        SandboxOverride::NoOverride,
        "explicit escalation would drop deny-read filesystem policy, so keep the first attempt sandboxed",
    );
    assert!(!unsandboxed_execution_allowed(&file_system_policy));
    assert_eq!(
        sandbox_permissions_preserving_denied_reads(
            SandboxPermissions::RequireEscalated,
            &file_system_policy,
        ),
        SandboxPermissions::UseDefault,
    );
    assert_eq!(
        sandbox_permissions_preserving_denied_reads(
            SandboxPermissions::WithAdditionalPermissions,
            &file_system_policy,
        ),
        SandboxPermissions::WithAdditionalPermissions,
    );
    assert_eq!(
        sandbox_permissions_preserving_denied_reads(
            SandboxPermissions::RequireEscalated,
            &FileSystemSandboxPolicy::default(),
        ),
        SandboxPermissions::RequireEscalated,
    );
    assert_eq!(
        sandbox_override_for_first_attempt(
            SandboxPermissions::WithAdditionalPermissions,
            &ExecApprovalRequirement::Skip {
                pre_approved: false,
                bypass_sandbox: true,
                proposed_execpolicy_amendment: None,
                pre_approved: false,
            },
            &file_system_policy,
        ),
        SandboxOverride::NoOverride,
        "exec-policy allow rules would drop deny-read filesystem policy, so keep the first attempt sandboxed",
    );
}

#[test]
fn pre_tool_use_approval_skips_exec_approval_prompt() {
    // PreToolUse hook `permissionDecision: allow` bypasses the approval prompt at execution.
    let requirement = ExecApprovalRequirement::NeedsApproval {
        reason: Some("requires approval".to_string()),
        proposed_execpolicy_amendment: None,
    };
    assert_eq!(
        apply_pre_tool_use_approval(
            requirement,
            /*approved*/ true,
            /*approval_required*/ false
        ),
        ExecApprovalRequirement::Skip {
            bypass_sandbox: false,
            proposed_execpolicy_amendment: None,
            pre_approved: true,
        }
    );
}

#[test]
fn missing_pre_tool_use_approval_preserves_exec_approval_prompt() {
    // No hook decision leaves the computed requirement untouched.
    let requirement = ExecApprovalRequirement::NeedsApproval {
        reason: Some("requires approval".to_string()),
        proposed_execpolicy_amendment: None,
    };
    assert_eq!(
        apply_pre_tool_use_approval(
            requirement.clone(),
            /*approved*/ false,
            /*approval_required*/ false
        ),
        requirement
    );
}

#[test]
fn pre_tool_use_ask_forces_exec_approval_prompt() {
    // PreToolUse hook `permissionDecision: ask` forces an approval prompt even when policy would skip.
    let requirement = ExecApprovalRequirement::Skip {
        bypass_sandbox: false,
        proposed_execpolicy_amendment: None,
        pre_approved: false,
    };
    assert_eq!(
        apply_pre_tool_use_approval(
            requirement,
            /*approved*/ false,
            /*approval_required*/ true
        ),
        ExecApprovalRequirement::NeedsApproval {
            reason: Some("PreToolUse hook requested approval".to_string()),
            proposed_execpolicy_amendment: None,
        }
    );
}

#[tokio::test]
async fn cached_session_approval_skips_reviewer_fetch() {
    let (session, _turn) = make_session_and_context().await;
    let reviewer_fetches = AtomicUsize::new(0);

    let first = with_cached_approval(
        &session.services,
        "counting_runtime",
        vec!["cached-command"],
        || async {
            reviewer_fetches.fetch_add(1, Ordering::Relaxed);
            ReviewDecision::ApprovedForSession
        },
    )
    .await;
    let second = with_cached_approval(
        &session.services,
        "counting_runtime",
        vec!["cached-command"],
        || async {
            reviewer_fetches.fetch_add(1, Ordering::Relaxed);
            ReviewDecision::ApprovedForSession
        },
    )
    .await;

    assert_eq!(
        (first, second, reviewer_fetches.load(Ordering::Relaxed)),
        (
            ReviewDecision::ApprovedForSession,
            ReviewDecision::ApprovedForSession,
            1
        )
    );
}
