# Prompt-Context Hooks

Hook binaries registered under `SessionStart`, `UserPromptSubmit`, and `Stop` events can inject additional context into the model prompt by returning `{ "hookSpecificOutput": { "additionalContext": "..." } }` on stdout; this fork records hook context as developer messages, while pending `Stop` hook context is prepended to the next user message. The implementation spans `codex-rs/hooks/src/events/` (per-event parsers), `codex-rs/hooks/src/engine/output_parser.rs` (stdout parsing), `codex-rs/core/src/session/turn.rs` (prepend helper and CRLF separator), `codex-rs/core/src/state/session.rs` (pending-stop-hook context storage), and `codex-rs/tui/src/history_cell/hook_cell.rs` (handler-name rendering). See docs/osso_fork.md for the fork-divergence index; how it works belongs in docs/wiki/systems/prompt-context-hooks.md.

## What it must do

### Context injection

- [x] A `SessionStart` hook whose stdout contains `additionalContext` sends that text to the model as developer context before the first user message (`session_start_additional_context_reaches_first_model_request` in `codex-rs/core/tests/suite/hooks.rs`; parser coverage in `plain_stdout_becomes_model_context` in `codex-rs/hooks/src/events/session_start.rs`).
- [x] A blocked `UserPromptSubmit` hook can persist `additionalContext` into the next model request as developer context while keeping the blocked prompt out of the request (`blocked_user_prompt_submit_persists_additional_context_for_next_turn` in `codex-rs/core/tests/suite/hooks.rs`; input assembly coverage in `user_prompt_hook_additional_context_is_prepended_to_input` in `codex-rs/core/src/session/tests.rs`).
- [x] A `Stop` hook returning `additionalContext` stores it on session state, consumes it once on the following user prompt, and prepends it before the accepted prompt in the next model request (`stop_hook_additional_context_reaches_next_model_request` in `codex-rs/core/tests/suite/hooks.rs`; `stop_hook_additional_context_is_prepended_to_following_user_input` in `codex-rs/core/src/session/tests.rs`; `pending_stop_hook_additional_context_is_taken_once` in `codex-rs/core/src/state/session_tests.rs`).
- [x] When the hook update is a plain text (single-item) replacement, the context is prepended rather than replacing the existing input (`single_text_user_prompt_hook_update_is_prepended_instead_of_replacing_input` in `codex-rs/core/src/session/tests.rs`).
- [x] When the hook update is an array replacement, the input is replaced wholesale rather than prepended (`array_user_prompt_hook_update_still_replaces_input` in `codex-rs/core/src/session/tests.rs`).

### Multiple-block separation

- [x] Repeated hook context prepends are separated by CRLF and inserted as distinct model input items, not concatenated (`prepend_user_text_input_separates_multiple_prepended_context_blocks` in `codex-rs/core/src/session/tests.rs`).
- [x] Prepending inserts the hook context before existing input items (`prepend_user_text_input_adds_context_before_existing_items` in `codex-rs/core/src/session/tests.rs`).

### Hook label rendering

- [x] Hook status cells render the configured hook status message so the operator can identify which hook output produced the text (`visible_hook_without_animations_omits_spinner` and `completed_hook_header_includes_status_message` in `codex-rs/tui/src/history_cell/hook_cell.rs`).

### Stop-hook context handling

- [x] A `Stop` hook returning `continue=false` stops the session and may carry a reason; when paired with a block decision, it clears block state and emits no continuation fragments (`continue_false_overrides_block_decision` in `codex-rs/hooks/src/events/stop.rs`).
- [x] `SessionStart` `continue=false` stops the session while preserving any emitted context in the parsed handler data (`continue_false_preserves_context_for_later_turns` in `codex-rs/hooks/src/events/session_start.rs`).
- [x] `UserPromptSubmit` `continue=false` preserves emitted context in the parsed handler data (`continue_false_preserves_context_for_later_turns` in `codex-rs/hooks/src/events/user_prompt_submit.rs`).

### Input normalization on steer

- [x] When the user steers mid-turn, the pending input is normalized to strip any previously prepended hook context before re-submission (`steer_input_does_not_replay_unchanged_additional_context` in `codex-rs/core/src/session/tests.rs`).

## How it works

- `docs/wiki/systems/prompt-context-hooks.md` (stub — not yet written).
- `docs/osso_fork.md` — fork-divergence index entry.

## Implementation inventory

- `codex-rs/hooks/src/events/stop.rs` — stop-event parser; surfaces `continue=false` and `additionalContext`.
- `codex-rs/hooks/src/events/session_start.rs` — session-start parser; plain stdout and `additionalContext` become model context.
- `codex-rs/hooks/src/events/user_prompt_submit.rs` — user-prompt-submit parser; `additionalContext` prepended to user message.
- `codex-rs/hooks/src/events/common.rs` — shared parsing utilities and `apply_patch` translation (see docs/specs/apply-patch-claude-translation.md).
- `codex-rs/hooks/src/engine/output_parser.rs` — parses raw hook stdout into typed output structs.
- `codex-rs/hooks/src/schema.rs` — JSON schema definitions for hook I/O contracts.
- `codex-rs/hooks/schema/generated/stop.command.output.schema.json` — generated JSON schema for stop hook output.
- `codex-rs/core/src/session/turn.rs` — `prepend_user_text_input` helper; CRLF spacer between multiple context blocks.
- `codex-rs/core/src/state/session.rs` — stores pending stop-hook additional context between turns.
- `codex-rs/tui/src/history_cell/hook_cell.rs` — renders hook run rows with event-kind label; coalesces fast/quiet runs.

## Tests asserting this spec

- `codex-rs/hooks/src/events/session_start.rs` — `plain_stdout_becomes_model_context`, `continue_false_preserves_context_for_later_turns`
- `codex-rs/hooks/src/events/user_prompt_submit.rs` — `continue_false_preserves_context_for_later_turns`
- `codex-rs/hooks/src/events/stop.rs` — `block_decision_with_reason_sets_continuation_prompt`, `block_decision_without_reason_is_invalid`, `continue_false_overrides_block_decision`
- `codex-rs/core/src/session/tests.rs` — `single_text_user_prompt_hook_update_is_prepended_instead_of_replacing_input`, `array_user_prompt_hook_update_still_replaces_input`, `user_prompt_hook_additional_context_is_prepended_to_input`, `prepend_user_text_input_adds_context_before_existing_items`, `prepend_user_text_input_separates_multiple_prepended_context_blocks`, `stop_hook_additional_context_is_prepended_to_following_user_input`, `steer_input_does_not_replay_unchanged_additional_context`
- `codex-rs/core/tests/suite/hooks.rs` — `session_start_additional_context_reaches_first_model_request`, `blocked_user_prompt_submit_persists_additional_context_for_next_turn`, `stop_hook_additional_context_reaches_next_model_request`
- `codex-rs/core/src/state/session_tests.rs` — `pending_stop_hook_additional_context_is_taken_once`
- `codex-rs/tui/src/history_cell/hook_cell.rs` — `visible_hook_without_animations_omits_spinner`, `completed_hook_header_includes_status_message`, `completed_hook_multiline_context_preserves_display_and_raw_lines`
- `codex-rs/tui/src/chatwidget/tests/status_and_layout.rs` — `session_start_hook_events_render_snapshot`

## Validated with

- `just test -p codex-core session_start_additional_context_reaches_first_model_request blocked_user_prompt_submit_persists_additional_context_for_next_turn stop_hook_additional_context_reaches_next_model_request stop_hook_additional_context_is_prepended_to_following_user_input user_prompt_hook_additional_context_is_prepended_to_input single_text_user_prompt_hook_update_is_prepended_instead_of_replacing_input array_user_prompt_hook_update_still_replaces_input prepend_user_text_input_adds_context_before_existing_items prepend_user_text_input_separates_multiple_prepended_context_blocks pending_stop_hook_additional_context_is_taken_once steer_input_does_not_replay_unchanged_additional_context`
- `just test -p codex-hooks plain_stdout_becomes_model_context continue_false_preserves_context_for_later_turns block_decision_with_reason_sets_continuation_prompt continue_false_overrides_block_decision block_decision_without_reason_is_invalid`
- `just test -p codex-tui completed_hook_multiline_context_preserves_display_and_raw_lines session_start_hook_events_render_snapshot completed_hook_header_includes_status_message visible_hook_without_animations_omits_spinner`

## Known gaps (current cycle)

Upstream is actively refactoring the hooks crate. Watch for renames of `additional_context`/`additionalContext` JSON keys; changes to how `session/turn.rs` assembles user input items (the CRLF separator lives there); changes to `history_cell/hook_cell.rs` (upstream tends to rewrite the rendering paths). If upstream adds native Claude-format hook support, reconcile rather than drop this code.

## Out of scope

- None noted.
