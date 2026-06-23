# `--permission-prompt-tool` (MCP-delegated approval)

Lets Codex delegate "approve this tool call?" decisions to an external MCP
tool, matching Claude Code's `--permission-prompt-tool` wire protocol so a
single MCP server (e.g. `claude-bash-hook-approval`) works with both
harnesses. Source lives in `codex-rs/core/src/permission_prompt.rs` and
`codex-rs/codex-mcp/src/permission_prompt.rs`. Wire-shape reference:
`claude-agent-sdk-python` →
`src/claude_agent_sdk/_internal/query.py::PermissionResultAllow` and
`src/claude_agent_sdk/types.py::PermissionUpdate`.

## What it must do

### CLI / config surface

- [x] Accept `--permission-prompt-tool <mcp__server__tool>` on `codex` and `codex exec` (`permission_prompt_tool_flag_parses_for_interactive`, `parses_permission_prompt_tool_flag`).
- [x] Accept `permission_prompt_tool` in `~/.codex/config.toml` and via `-c permission_prompt_tool=...` overrides (`permission_prompt_tool_loads_from_config_and_cli_override`).
- [x] Thread the configured tool through `SessionConfiguration` so it's part of the per-session snapshot (`thread_config_snapshot_includes_permission_prompt_tool`).

### Approval loop

- [x] The command-approval permission-prompt helper calls a valid configured MCP tool before returning an approval-loop outcome, and it maps allow/deny/updated-input decisions into the existing shell/exec approval path (`allow_decision_returns_approved`, `deny_decision_returns_denied`, `permission_prompt_updated_input_command_rewrites_through_shell`).
- [x] No tool configured → fall through to the existing interactive prompt (`no_configured_tool_returns_none`).
- [x] Invalid tool name (not in `mcp__server__tool` shape) → fall through to the interactive prompt (`request_command_approval_invalid_permission_prompt_tool_falls_back_to_event`, `invalid_configured_tool_returns_none`).
- [x] Tool-call errors from the permission prompt tool → fall through to the interactive prompt (`call_tool_errors_fall_back_to_interactive_prompt`).
- [x] Malformed tool response (missing `behavior`, non-JSON, etc.) → fall through to the interactive prompt (`malformed_tool_response_falls_back_to_interactive_prompt`, `malformed_tool_response_missing_behavior_falls_back_to_interactive_prompt`).

### Decision shapes

- [x] `{"behavior":"allow"}` → command runs without further prompting (`allow_decision_returns_approved`).
- [x] `{"behavior":"allow","updatedInput":{...}}` → command runs with the rewritten input from `updatedInput` (`allow_decision_accepts_updated_input_contract`, `permission_prompt_updated_input_command_rewrites_through_shell`, `permission_prompt_updated_input_argv_rewrites_exact_command`, `shell_runtime_runs_permission_prompt_updated_input_command`).
- [x] `{"behavior":"deny","message":"..."}` → command is rejected as denied (`deny_decision_returns_denied`).
- [x] `updatedPermissions:[{type:"addRules",destination,behavior,rules:[...]}]` is honored when present alongside an allow decision (`session_allow_rule_suppresses_followup_prompt`, `user_settings_rule_persists_and_suppresses_followup_prompt`).

### Rule persistence

- [x] `destination:"session"` + `behavior:"allow"` rule suppresses future prompts for the matching `{toolName, ruleContent}` in the same run (`session_allow_rule_suppresses_followup_prompt`).
- [x] `destination:"userSettings"` writes the rule to `~/.codex/config.toml` and suppresses follow-up prompts through the active persisted-rule cache (`user_settings_rule_persists_and_suppresses_followup_prompt`).
- [x] `destination:"projectSettings"` writes to repo-root `.codex/config.toml` (`project_and_local_settings_rules_persist_to_repo_codex_files`).
- [x] `destination:"localSettings"` writes to `.codex/config.local.toml` (`project_and_local_settings_rules_persist_to_repo_codex_files`).
- [x] Persisting a `userSettings` rule writes a TOML rule entry for the matching tool and command (`user_settings_rule_persists_and_suppresses_followup_prompt`).
- [x] Non-session rules do NOT suppress in-memory follow-up prompts when no persisted-rule cache match is present (`non_session_rule_does_not_suppress_followup_prompt`).

### Hook import

- [x] `codex hooks import-claude` reads `permissionPromptTool` from the imported Claude settings and writes it to the Codex config (`apply_claude_settings_to_doc_imports_permission_prompt_tool`, `apply_claude_settings_to_doc_preserves_existing_permission_prompt_tool_when_absent`).

## How it works

- `docs/wiki/systems/permission-prompt-tool.md` (stub — not yet written).
- `docs/osso_fork.md` §1 covers the rebase-risk surface and the fork-divergence rationale.

## Implementation inventory

- `codex-rs/cli/src/main.rs` — CLI flag plumbing, `Settings` struct field, TOML overlay (`doc["permission_prompt_tool"]`), threading from `InteractiveArgs`/`ExecArgs` to session config.
- `codex-rs/utils/cli/src/shared_options.rs` — shared `--permission-prompt-tool` clap option.
- `codex-rs/exec/src/cli.rs` — exec-subcommand exposure.
- `codex-rs/exec/src/lib.rs` — exec dispatch picks up the option.
- `codex-rs/core/src/codex_thread.rs` — `permission_prompt_tool: Option<String>` on the session config struct.
- `codex-rs/core/src/config/mod.rs` — top-level config field + ConfigToml parsing + `SessionConfiguration` mapping.
- `codex-rs/core/src/config/edit.rs` — TOML-edit-based writer for persistent rule destinations.
- `codex-rs/core/src/permission_prompt.rs` — main module: input building, approval-loop entry point (`maybe_decide_command_approval_with_permission_prompt_tool`), session-rule cache, persistent-rule application, destination-aware writers.
- `codex-rs/codex-mcp/src/permission_prompt.rs` — MCP tool contract (input/output JSON shape, response parsing, decision body validation).
- `codex-rs/codex-mcp/src/lib.rs` — exports the contract.
- `codex-rs/core/src/session/{mod.rs, session.rs}` — session-side wiring of the approval loop into the shell/exec dispatch.
- `codex-rs/core/src/state/service.rs` — state plumbing for in-memory rule cache.
- `codex-rs/app-server/src/message_processor.rs` — exposes the option on the app-server side.
- `codex-rs/tui/src/lib.rs` — TUI configuration touchpoint.

## Tests asserting this spec

- `codex-rs/core/src/permission_prompt.rs` (inline `mod tests`):
  - `no_configured_tool_returns_none`
  - `invalid_configured_tool_returns_none`
  - `allow_decision_returns_approved`
  - `allow_decision_accepts_updated_input_contract`
  - `deny_decision_returns_denied`
  - `call_tool_errors_fall_back_to_interactive_prompt`
  - `malformed_tool_response_falls_back_to_interactive_prompt`
  - `malformed_tool_response_missing_behavior_falls_back_to_interactive_prompt`
  - `session_allow_rule_suppresses_followup_prompt`
  - `non_session_rule_does_not_suppress_followup_prompt`
  - `user_settings_rule_persists_and_suppresses_followup_prompt`
  - `project_and_local_settings_rules_persist_to_repo_codex_files`
  - `permission_prompt_updated_input_command_rewrites_through_shell`
  - `permission_prompt_updated_input_argv_rewrites_exact_command`
  - `shell_runtime_runs_permission_prompt_updated_input_command`
- `codex-rs/core/src/config/config_loader_tests.rs`:
  - `permission_prompt_tool_loads_from_config_and_cli_override`
- `codex-rs/core/src/session/tests.rs`:
  - `thread_config_snapshot_includes_permission_prompt_tool`
  - `request_command_approval_invalid_permission_prompt_tool_falls_back_to_event`
- `codex-rs/core/src/config/edit_tests.rs`:
  - `blocking_replace_mcp_servers_serializes_tool_approval_overrides`
- `codex-rs/cli/src/main.rs`:
  - `permission_prompt_tool_flag_parses_for_interactive`
  - `apply_claude_settings_to_doc_imports_permission_prompt_tool`
  - `apply_claude_settings_to_doc_preserves_existing_permission_prompt_tool_when_absent`
- `codex-rs/exec/src/cli_tests.rs`:
  - `parses_permission_prompt_tool_flag`

## Validated with

- `just fmt`
- `just write-config-schema`
- `just test -p codex-core permission_prompt_tool_loads_from_config_and_cli_override`
- `just test -p codex-core thread_config_snapshot_includes_permission_prompt_tool request_command_approval_invalid_permission_prompt_tool_falls_back_to_event no_configured_tool_returns_none invalid_configured_tool_returns_none allow_decision_returns_approved allow_decision_accepts_updated_input_contract deny_decision_returns_denied call_tool_errors_fall_back_to_interactive_prompt malformed_tool_response_falls_back_to_interactive_prompt malformed_tool_response_missing_behavior_falls_back_to_interactive_prompt session_allow_rule_suppresses_followup_prompt non_session_rule_does_not_suppress_followup_prompt user_settings_rule_persists_and_suppresses_followup_prompt project_and_local_settings_rules_persist_to_repo_codex_files`
- `just test -p codex-core blocking_replace_mcp_servers_serializes_tool_approval_overrides`
- `just test -p codex-core allow_decision_accepts_updated_input_contract permission_prompt_updated_input_command_rewrites_through_shell permission_prompt_updated_input_argv_rewrites_exact_command shell_runtime_runs_permission_prompt_updated_input_command`
- `just test -p codex-cli permission_prompt_tool_flag_parses_for_interactive apply_claude_settings_to_doc_imports_permission_prompt_tool apply_claude_settings_to_doc_preserves_existing_permission_prompt_tool_when_absent`
- `just test -p codex-exec parses_permission_prompt_tool_flag`
- `just test -p codex-app-server collect_resume_override_mismatches_includes_service_tier`

## Out of scope

- Reimplementing Claude Code's full rule-matching syntax. Current implementation does exact `ruleContent` equality only; globbing/regex matching can land later.
- A Codex-native TUI for the approval modal. The existing interactive prompt is the fallback when no MCP tool is configured.
- Rebase-risk tracking. During merge planning, re-run the permission-prompt
  tests listed in `Tests asserting this spec`.
