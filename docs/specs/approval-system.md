# Approval System

The approval system controls when Codex asks before running tools, who reviews
those requests, and how no-prompt modes behave. The core contract lives in
`codex-rs/protocol/src/protocol.rs`, shared approval presets live in
`codex-rs/utils/approval-presets`, and approval execution is coordinated by
`codex-rs/core/src/tools/orchestrator.rs`. Implementation details belong in
`docs/wiki/systems/approval-system.md`.

## What it must do

### Approval policies

- [x] Support normal ask mode as `on-request`, where sandbox-restricted actions can require approval and externally sandboxed actions can skip extra exec approval (`restricted_sandbox_requires_exec_approval_on_request`, `external_sandbox_skips_exec_approval_on_request`).
- [x] Support no-prompt reject mode as `never`, where approval-required actions are rejected or returned to the model instead of being shown to any reviewer (`dangerous_command_forbidden_in_external_sandbox_when_policy_matches`, `default_exec_approval_requirement_rejects_sandbox_prompt_when_granular_disables_it`, `never_and_auto_approve_convert_to_distinct_policies`).
- [x] Support no-prompt approve mode as `auto-approve`, where approval-required actions are treated as approved without user or LLM review (`approval_policy_auto_approve_loads_from_config`, `auto_approve_policy_skip_does_not_run_llm_reviewer`).
- [x] Keep `never` and `auto-approve` distinct on the wire, in CLI
  parsing, in app-server protocol types, and in TUI status surfaces; keep config loading able to load `auto-approve`
  (`ask_for_approval_never_and_auto_approve_remain_distinct`,
  `never_and_auto_approve_convert_to_distinct_policies`,
  `approval_policy_auto_approve_loads_from_config`,
  `status_permissions_workspace_never_shows_never_label`,
  `status_permissions_workspace_auto_approve_shows_auto_approve_label`).
- [x] Map `--dangerously-bypass-approvals-and-sandbox` to disabled
  sandbox/full access only; it must not change the configured approval mode.

### Approval reviewers

- [x] Support user-reviewed approvals for `on-request` (`sandbox_selection_preserves_approval_policy_and_reviewer`, `restricted_sandbox_requires_exec_approval_on_request`).
- [x] Support LLM-approved approvals as `on-request` with the approval reviewer set to the auto-reviewer override value (`sandbox_selection_preserves_approval_policy_and_reviewer`, `approvals_selection_sends_approvals_reviewer_in_override_turn_context`).
- [x] Show LLM-approved mode as an explicit `/approvals` choice (`approval_and_sandbox_commands_open_while_task_running`, `approvals_selection_sends_approvals_reviewer_in_override_turn_context`), separate from
  both `never` and `auto-approve`.
- [x] Do not run the LLM-approved reviewer when an action has already been approved (`pre_tool_use_approved_skip_does_not_run_llm_reviewer`) by a hook, cached approval, or explicit policy decision
  (`pre_tool_use_approved_skip_does_not_run_llm_reviewer`,
  `explicit_policy_skip_does_not_run_llm_reviewer`,
  `auto_approve_policy_skip_does_not_run_llm_reviewer`,
  `cached_session_approval_does_not_run_llm_reviewer`,
  `cached_session_approval_skips_reviewer_fetch`).

### Presets and UI

- [x] Provide an approvals command handler (`approval_and_sandbox_commands_open_while_task_running`) that opens the approval preset
  selector (`approval_and_sandbox_commands_open_while_task_running`,
  `approvals_selection_popup_snapshot`).
- [x] Provide a sandbox command handler (`sandbox_selection_preserves_approval_policy_and_reviewer`) that opens the sandbox/profile
  selector without changing approval behavior
  (`approval_and_sandbox_commands_open_while_task_running`,
  `profile_permissions_selection_popup_snapshot`).
- [x] Remove `/permissions` from the slash-command surface (`permissions_command_is_removed`) so approval behavior
  and sandbox access are not presented as one combined mode
  (`permissions_command_is_removed`).
- [x] Include at least these user-visible choices in the approval selector (`approvals_selection_popup_snapshot`):
  Ask Me, LLM Approved, Never Ask/Deny, and Auto Approve
  (`approval_and_sandbox_commands_open_while_task_running`,
  `approvals_selection_sends_approvals_reviewer_in_override_turn_context`,
  `approvals_selection_popup_snapshot`).
- [x] Include at least these user-visible choices in the sandbox selector (`profile_permissions_selection_popup_snapshot`):
  Read Only where supported, Default/Workspace Write, and Full Access
  (`profile_permissions_selection_popup_snapshot`,
  `profile_permissions_selection_popup_with_custom_profiles_snapshot`,
  `approvals_selection_popup_snapshot_windows_degraded_sandbox`).
- [x] Avoid labels that make `never` sound like approval by default (`status_permissions_workspace_never_shows_never_label`, `approvals_selection_popup_snapshot`).

### Approval and sandbox matrix

For shell actions that need permissions beyond the active sandbox, Codex must
take this decision:

| `/sandbox` mode | `/approvals` Ask Me | `/approvals` LLM Approved | `/approvals` Never Ask/Deny | `/approvals` Auto Approve |
| --- | --- | --- | --- | --- |
| Read Only | Ask user. | Ask LLM reviewer. | Reject without prompting. | Run as approved. |
| Default/Workspace Write | Ask user. | Ask LLM reviewer. | Reject without prompting. | Run as approved. |
| Full Access | Run; no sandbox escalation is needed. | Run; no sandbox escalation is needed. | Run; no sandbox escalation is needed. | Run; no sandbox escalation is needed. |

- [x] Test the full matrix above in core sandbox approval tests.
- [x] Test that the LLM Approved selector maps to the same core approval
  requirement as Ask Me while setting the auto-reviewer.
- [x] Test that `--dangerously-bypass-approvals-and-sandbox` only changes the
  sandbox decision to Full Access and does not change `/approvals`.

### Hooks and external approval engines

- [x] Preserve hook decision parsing for allow, ask, and deny outcomes before Codex prompts (`permission_decision_allow_without_updated_input_grants_approval`, `permission_decision_ask_continues_with_approval_required`, `permission_decision_deny_blocks_processing`).
- [x] Treat pre-approved tool invocations as already approved (`pre_tool_use_approved_skip_does_not_run_llm_reviewer`) so Codex does not ask a
  human or run the LLM-approved reviewer again (`pre_tool_use_approved_skip_does_not_run_llm_reviewer`).
- [x] Ensure hook compatibility never maps Codex `never` to Claude `bypassPermissions` (`test_never_policy_does_not_enable_bypass_permission_mode` in `/syncthing/Sync/Projects/claude/claude-bash-hook/src/access_mode_tests.rs`).
- [x] Allow hook compatibility to map Codex `auto-approve` to `bypassPermissions` (`test_auto_approve_policy_enables_bypass_permission_mode` in `/syncthing/Sync/Projects/claude/claude-bash-hook/src/access_mode_tests.rs`).
- [x] Treat Bash hook passthrough as "defer to Codex approval": Ask Me and LLM
  Approved require approval, Never Ask/Deny rejects, and Auto Approve runs
  without prompting.

## How it works

- See `docs/wiki/systems/approval-system.md` for approval flow internals.
- See `docs/specs/permission-prompt-tool.md` for the MCP permission prompt tool
  contract.

## Implementation inventory

- `codex-rs/protocol/src/protocol.rs` — core `AskForApproval` wire/config enum.
- `codex-rs/app-server-protocol/src/protocol/v2/shared.rs` — app-server v2
  mirror of the approval enum.
- `codex-rs/utils/cli/src/approval_mode_cli_arg.rs` — CLI approval-policy
  values.
- `codex-rs/utils/approval-presets/src/lib.rs` — shared built-in approval and
  permission presets.
- `codex-rs/cli/src/main.rs` — top-level CLI flag conflict handling and
  dangerous-bypass override mapping.
- `codex-rs/core/src/tools/orchestrator.rs` — central approval, reviewer,
  sandbox attempt, and retry flow.
- `codex-rs/core/src/tools/sandboxing.rs` — approval requirement model and
  pre-tool hook approval application.
- `codex-rs/core/src/hook_runtime.rs` and `codex-rs/core/src/session/turn.rs`
  — hook permission-mode compatibility decisions, including Bash passthrough
  handling.
- `codex-rs/core/src/exec_policy.rs` — command policy decisions and prompt
  rejection semantics.
- `codex-rs/core/src/tools/runtimes/shell/unix_escalation.rs` — shell
  escalation prompt handling.
- `codex-rs/core/src/hook_runtime.rs` — hook permission-mode compatibility payloads.
- `codex-rs/core/src/session/turn.rs` — turn-level hook permission-mode compatibility payloads.
- `codex-rs/tui/src/slash_command.rs` — `/approvals` and `/sandbox` command
  registration.
- `codex-rs/tui/src/chatwidget/slash_dispatch.rs` — slash-command dispatch to
  the approvals and sandbox popups.
- `codex-rs/tui/src/chatwidget.rs` — approval and sandbox selector rendering
  and selection actions.
- `/syncthing/Sync/Projects/claude/claude-bash-hook/src/main.rs` — hook-side
  Codex approval-policy compatibility.
- `/syncthing/Sync/Projects/claude/claude-bash-hook/src/tool_handlers.rs` — hook-side edit-mode decisions for non-Bash tools.

## Tests asserting this spec

- `codex-rs/core/src/exec_policy_tests.rs`
- `codex-rs/core/src/config/config_tests.rs`
- `codex-rs/core/src/tools/orchestrator_tests.rs`
- `codex-rs/core/src/tools/sandboxing_tests.rs`
- `codex-rs/core/src/tools/runtimes/shell/unix_escalation_tests.rs`
- `codex-rs/app-server-protocol/src/protocol/v2/tests.rs`
- `codex-rs/utils/cli/src/approval_mode_cli_arg.rs`
- `codex-rs/tui/src/chatwidget/tests/permissions.rs`
- `codex-rs/tui/src/chatwidget/tests/slash_commands.rs`
- `codex-rs/tui/src/status/tests.rs`
- `codex-rs/tui/src/slash_command.rs`
- `/syncthing/Sync/Projects/claude/claude-bash-hook/src/access_mode_tests.rs`

## Validated with

- `just test -p codex-core default_exec_approval_requirement_rejects_sandbox_prompt_when_granular_disables_it default_exec_approval_requirement_keeps_prompt_when_granular_allows_sandbox_approval external_sandbox_skips_exec_approval_on_request restricted_sandbox_requires_exec_approval_on_request`
- `just test -p codex-cli dangerous_bypass_conflicts_with_approval_policy dangerous_bypass_maps_to_auto_approve_and_danger_full_access resume_merges_dangerously_bypass_flag`
- `just test -p codex-core approval_policy_auto_approve_loads_from_config`
- `just test -p codex-app-server-protocol ask_for_approval_never_and_auto_approve_remain_distinct ask_for_approval_granular_round_trips_request_permissions_flag`
- `just test -p codex-utils-cli never_and_auto_approve_convert_to_distinct_policies`
- `just test -p codex-tui permissions_command_is_removed approvals_selection_popup_snapshot approval_and_sandbox_commands_open_while_task_running profile_permissions_selection_popup_snapshot profile_permissions_selection_popup_with_custom_profiles_snapshot`
- `just test -p codex-tui approval_and_sandbox_commands_open_while_task_running`
- `just test -p codex-tui sandbox_selection_preserves_approval_policy_and_reviewer`
- `just test -p codex-tui status_permissions_workspace_never_shows_never_label status_permissions_workspace_auto_approve_shows_auto_approve_label`
- `just test -p codex-core pre_tool_use_approved_skip_does_not_run_llm_reviewer explicit_policy_skip_does_not_run_llm_reviewer auto_approve_policy_skip_does_not_run_llm_reviewer cached_session_approval_does_not_run_llm_reviewer cached_session_approval_skips_reviewer_fetch`
- `cargo test access_mode_tests` in `/syncthing/Sync/Projects/claude/claude-bash-hook`

## Out of scope

- Replacing the hook rule engine with Codex-native rule matching.
- Changing the internal name of the auto-reviewer/guardian subsystem; this spec
  only requires the user-facing approval preset to be understandable.
- Rebase-risk tracking. Re-verify the approval surfaces listed in
  `docs/specs/permission-prompt-tool.md` and
  `docs/specs/pre-tool-use-rewrites.md` during merge planning.
