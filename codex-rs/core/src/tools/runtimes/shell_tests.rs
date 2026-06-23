use super::*;
use crate::session::tests::make_session_and_context;
use crate::shell::Shell;
use crate::tools::sandboxing::SandboxAttempt;
use crate::tools::sandboxing::ToolCtx;
use codex_exec_server::Environment;
use codex_protocol::config_types::WindowsSandboxLevel;
use codex_sandboxing::SandboxManager;
use codex_sandboxing::SandboxType;
use codex_utils_path_uri::PathUri;
use pretty_assertions::assert_eq;
use std::sync::Arc;

#[tokio::test]
async fn approval_key_includes_environment_id() {
    let cwd = AbsolutePathBuf::try_from(std::env::current_dir().expect("read current dir"))
        .expect("current dir is absolute");
    let mut request = ShellRequest {
        command: vec!["echo".to_string(), "hello".to_string()],
        turn_environment: TurnEnvironment::new(
            "remote".to_string(),
            Arc::new(Environment::default_for_tests()),
            PathUri::from_abs_path(&cwd),
            /*shell*/ None,
        ),
        shell_type: None,
        hook_command: "echo hello".to_string(),
        cwd: cwd.clone(),
        timeout_ms: None,
        cancellation_token: CancellationToken::new(),
        env: HashMap::new(),
        explicit_env_overrides: HashMap::new(),
        network: None,
        sandbox_permissions: SandboxPermissions::UseDefault,
        additional_permissions: None,
        #[cfg(unix)]
        additional_permissions_preapproved: false,
        justification: None,
        exec_approval_requirement: ExecApprovalRequirement::Skip {
            pre_approved: false,
            bypass_sandbox: false,
            proposed_execpolicy_amendment: None,
        },
    };
    let runtime = ShellRuntime::for_shell_command(ShellRuntimeBackend::ShellCommandClassic);
    let original_key = runtime.approval_keys(&request);
    request.turn_environment.environment_id = "other".to_string();
    let other_key = runtime.approval_keys(&request);

    assert_ne!(original_key, other_key);
}

#[tokio::test]
async fn shell_runtime_runs_permission_prompt_updated_input_command() {
    let cwd = AbsolutePathBuf::try_from(std::env::current_dir().expect("read current dir"))
        .expect("current dir is absolute");
    let bash = Shell {
        shell_type: ShellType::Bash,
        shell_path: "/bin/bash".into(),
    };
    let request = ShellRequest {
        command: vec![
            "/bin/bash".to_string(),
            "-c".to_string(),
            "printf original".to_string(),
        ],
        turn_environment: TurnEnvironment::new(
            "local".to_string(),
            Arc::new(Environment::default_for_tests()),
            PathUri::from_abs_path(&cwd),
            Some(bash),
        ),
        shell_type: Some(ShellType::Bash),
        hook_command: "printf original".to_string(),
        cwd: cwd.clone(),
        timeout_ms: None,
        cancellation_token: CancellationToken::new(),
        env: HashMap::new(),
        explicit_env_overrides: HashMap::new(),
        network: None,
        sandbox_permissions: SandboxPermissions::UseDefault,
        additional_permissions: None,
        #[cfg(unix)]
        additional_permissions_preapproved: false,
        justification: None,
        exec_approval_requirement: ExecApprovalRequirement::Skip {
            pre_approved: false,
            bypass_sandbox: false,
            proposed_execpolicy_amendment: None,
        },
    };
    let (session, turn) = make_session_and_context().await;
    let session = Arc::new(session);
    let turn = Arc::new(turn);
    let tool_ctx = ToolCtx {
        session,
        turn: Arc::clone(&turn),
        call_id: "call-rewrite".to_string(),
        tool_name: codex_tools::ToolName::plain("shell"),
    };
    let manager = SandboxManager::new();
    let workspace_roots = turn.config.effective_workspace_roots();
    let attempt = SandboxAttempt {
        sandbox: SandboxType::None,
        permissions: &turn.permission_profile,
        enforce_managed_network: false,
        manager: &manager,
        sandbox_cwd: &PathUri::from_abs_path(&cwd),
        workspace_roots: workspace_roots.as_slice(),
        codex_linux_sandbox_exe: None,
        use_legacy_landlock: false,
        windows_sandbox_level: WindowsSandboxLevel::Disabled,
        windows_sandbox_private_desktop: false,
        network_denial_cancellation_token: None,
    };
    let mut runtime = ShellRuntime::for_shell_command(ShellRuntimeBackend::ShellCommandClassic);
    runtime.permission_prompt_updated_input =
        Some(serde_json::json!({ "command": "printf rewritten" }));

    let output = runtime
        .run(&request, &attempt, &tool_ctx)
        .await
        .expect("rewritten command should run");

    assert_eq!(output.aggregated_output.text, "rewritten");
}
