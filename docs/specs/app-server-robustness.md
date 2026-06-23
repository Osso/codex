# App-server & MCP robustness fixes

This spec covers a cluster of six independent bug fixes to the app-server and MCP layers carried by the osso fork. The fixes address notification backpressure, auth staleness, a debug-only login-issuer escape hatch, TUI status-timer accuracy, runtime feature-flag lookup for goal RPCs, and MCP startup completion forwarding. Primary source lives in `codex-rs/app-server` and `codex-rs/app-server-client`; TUI-side changes touch `codex-rs/tui` and `codex-rs/core`. See `docs/osso_fork.md` for the fork-divergence index; how it works belongs in `docs/wiki/systems/app-server-robustness.md`.

## What it must do

### MCP startup notifications under backpressure
- [x] When the app-server client is slow to drain its receive buffer, MCP startup status notifications are queued rather than dropped (`remote_backpressure_preserves_delivery_required_notifications`, `event_requires_delivery_marks_transcript_and_terminal_events` in `codex-rs/app-server-client/src/lib.rs`).
- [x] No startup notification is silently lost when the client channel is at capacity (`remote_backpressure_preserves_delivery_required_notifications` in `codex-rs/app-server-client/src/lib.rs`).

### Auth visibility after login
- [x] App-server auth-status reads after a login cycle return the freshly logged-in token without restarting the test server (`get_auth_status_with_api_key_refresh_requested` in `codex-rs/app-server/tests/suite/auth.rs`).
- [x] Account read after a login cycle returns the new account data (`get_account_with_api_key` in `codex-rs/app-server/tests/suite/v2/account.rs`).

### Login issuer override gating
- [x] The app-server login issuer override is accepted in the normal test build, and release-gated coverage rejects or ignores the override (`login_account_chatgpt_uses_debug_oauth_overrides` and release-only `login_account_chatgpt_ignores_debug_oauth_overrides_in_release` in `codex-rs/app-server/tests/suite/v2/account.rs`).
- [x] Release builds cannot be directed to trust a test issuer via the override path (release-only `login_account_chatgpt_ignores_debug_oauth_overrides_in_release` in `codex-rs/app-server/tests/suite/v2/account.rs`).

### TUI status timer reset on MCP startup
- [x] When MCP startup begins while another task is already running, the bottom-pane status row restarts its elapsed timer from zero rather than continuing the previous task's elapsed time (`mcp_startup_resets_status_elapsed_when_agent_turn_is_already_running` in `codex-rs/tui/src/chatwidget/tests/mcp_startup.rs`).
- [x] Timing-only runtime metrics (no non-timing fields populated) are no longer treated as empty (`runtime_metrics_summary_is_not_empty_when_only_timing_fields_are_set` in `codex-rs/otel/src/metrics/runtime_metrics_tests.rs`).

### Runtime goal feature enablement in app-server goal RPCs
- [x] `thread/goal/get` resolves the current feature-flag state via `ConfigManager` rather than the startup `Config` snapshot, so `/experimental goal` toggled after startup is honored (`thread_goal_get_honors_goal_feature_enabled_after_startup` in `codex-rs/app-server/tests/suite/v2/thread_resume.rs`).
- [x] A test asserts that `thread/goal/get` succeeds after goal feature is enabled post-startup (`thread_goal_get_honors_goal_feature_enabled_after_startup` in `codex-rs/app-server/tests/suite/v2/thread_resume.rs`).

### MCP startup completion summaries forwarded through app-server
- [x] App-server conversion turns `McpStartupComplete` summaries into terminal `mcpServer/startupStatus/updated` notifications (`mcp_startup_complete_summary_becomes_terminal_status_notifications` in `codex-rs/app-server/src/bespoke_event_handling.rs`).
- [x] Regression coverage in `codex-rs/tui/src/chatwidget/tests/mcp_startup.rs` (`core_mcp_startup_complete_settles_missing_terminal_update`, `app_server_mcp_startup_after_lag_can_settle_without_starting_updates`, `app_server_mcp_startup_after_lag_preserves_partial_terminal_only_round`).

## How it works

- `docs/wiki/systems/app-server-robustness.md` (stub — not yet written).
- `docs/osso_fork.md` — fork-divergence index entry.

## Implementation inventory

- `codex-rs/app-server-client/src/lib.rs` — client-side channel and drain logic; backpressure queuing for startup notifications.
- `codex-rs/app-server-client/src/remote.rs` — remote transport; coordinates notification delivery under slow drain.
- `codex-rs/app-server/src/in_process.rs` — in-process transport; mirrors backpressure fix for embedded use.
- `codex-rs/app-server/src/message_processor.rs` — handles auth reload before account reads; contains login issuer override gating; routes goal RPCs to `ConfigManager` for live feature resolution.
- `codex-rs/app-server/src/request_processors/thread_goal_processor.rs` — goal RPC processor; reads feature enablement from `ConfigManager` instead of startup snapshot.
- `codex-rs/app-server/src/bespoke_event_handling.rs` — converts `McpStartupComplete` core event into terminal `mcpServer/startupStatus/updated` notifications.
- `codex-rs/tui/src/status_indicator_widget.rs` — bottom-pane timer widget; reset logic for MCP startup rounds.
- `codex-rs/tui/src/bottom_pane/mod.rs` — bottom pane orchestration; passes timer reset signal on MCP startup.
- `codex-rs/tui/src/chatwidget.rs` — top-level TUI event routing; triggers timer reset when MCP startup begins.
- `codex-rs/otel/src/metrics/runtime_metrics.rs` — runtime metrics; timing-only metrics no longer evaluated as empty.

## Tests asserting this spec

- `codex-rs/app-server-client/src/lib.rs` — `event_requires_delivery_marks_transcript_and_terminal_events`, `remote_backpressure_preserves_delivery_required_notifications`
- `codex-rs/app-server/tests/suite/auth.rs` — `get_auth_status_with_api_key_refresh_requested`
- `codex-rs/app-server/tests/suite/v2/account.rs` — `get_account_with_api_key`, `login_account_chatgpt_uses_debug_oauth_overrides`, release-only `login_account_chatgpt_ignores_debug_oauth_overrides_in_release`
- `codex-rs/app-server/tests/suite/v2/thread_resume.rs` — `thread_goal_get_honors_goal_feature_enabled_after_startup`
- `codex-rs/app-server/src/bespoke_event_handling.rs` — `mcp_startup_complete_summary_becomes_terminal_status_notifications`
- `codex-rs/app-server/tests/suite/v2/thread_start.rs` — `thread_start_emits_mcp_server_status_updated_notifications`
- `codex-rs/tui/src/chatwidget/tests/mcp_startup.rs` — `mcp_startup_resets_status_elapsed_when_agent_turn_is_already_running`, `core_mcp_startup_complete_settles_missing_terminal_update`, `app_server_mcp_startup_after_lag_can_settle_without_starting_updates`, `app_server_mcp_startup_after_lag_preserves_partial_terminal_only_round`
- `codex-rs/otel/src/metrics/runtime_metrics_tests.rs` — `runtime_metrics_summary_is_not_empty_when_only_timing_fields_are_set`

## Validated with

- `just test -p codex-app-server-client event_requires_delivery_marks_transcript_and_terminal_events remote_backpressure_preserves_delivery_required_notifications`
- `just test -p codex-otel runtime_metrics_summary_is_not_empty_when_only_timing_fields_are_set`
- `just test -p codex-app-server mcp_startup_complete_summary_becomes_terminal_status_notifications thread_goal_get_honors_goal_feature_enabled_after_startup login_account_chatgpt_uses_debug_oauth_overrides get_auth_status_with_api_key_refresh_requested get_account_with_api_key thread_start_emits_mcp_server_status_updated_notifications`
- `just test -p codex-tui mcp_startup_resets_status_elapsed_when_agent_turn_is_already_running core_mcp_startup_complete_settles_missing_terminal_update app_server_mcp_startup_after_lag_can_settle_without_starting_updates app_server_mcp_startup_after_lag_preserves_partial_terminal_only_round`

## Known gaps (current cycle)

Upstream owns `codex-rs/app-server/src/message_processor.rs`, `codex-rs/app-server/src/bespoke_event_handling.rs`, and the app-server-client transport files heavily. Carry forward as surgical hunks; watch for upstream notification-pipeline refactors and auth-flow changes that may conflict. Risk level: **Medium**.

## Out of scope

- None noted.
