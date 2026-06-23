# TUI customization

This fork adds user-facing tweaks to the Codex TUI that are absent from upstream: two configurable markdown colors (`strong_color`, `code_color`), overlay navigation remaps, a transcript-height cache, a double-Esc backtrack picker, suppressed completion notifications for queued follow-up turns, and a keyboard-event flush on terminal restore. Source lives primarily under `codex-rs/tui/src/`, with color configuration threaded through `codex-rs/config/src/types.rs` (`TuiConfig`) and `codex-rs/core/src/config/mod.rs`. See docs/osso_fork.md for the fork-divergence index; how it works belongs in docs/wiki/systems/tui-customization.md.

## What it must do

### Colors

- [x] The TUI config `strong_color` field accepts an optional hex color string and feeds the configured strong-markdown style (`load_config_accepts_tui_markdown_hex_colors`, `markdown_styles_apply_configured_strong_and_code_colors`).
- [x] The TUI config `code_color` field accepts an optional hex color string and feeds the configured inline-code markdown style (`load_config_accepts_tui_markdown_hex_colors`, `markdown_styles_apply_configured_strong_and_code_colors`).
- [x] A shared hex-parsing helper converts both color strings; invalid values are rejected at config load time (`parse_tui_hex_color_accepts_hash_and_bare_forms`, `parse_tui_hex_color_rejects_invalid_values`, `load_config_rejects_invalid_tui_strong_color`, `load_config_rejects_invalid_tui_code_color`).

### Overlay navigation

- [x] The transcript/pager overlay maps Up/Down keys for line navigation and Esc to quit, replacing prior q/Ctrl+C transcript quit bindings (`pager_view_up_down_scroll_by_one_line`, `transcript_overlay_closes_on_esc_not_legacy_pager_close_keys`).
- [x] The key remaps are covered in both `codex-rs/tui/src/pager_overlay.rs` and `codex-rs/tui/src/app_backtrack.rs` (`pager_view_up_down_scroll_by_one_line`, `transcript_overlay_closes_on_esc_not_legacy_pager_close_keys`, `preview_overlay_routes_up_down_esc_and_enter`, `idle_overlay_routes_esc_and_up_only`).

### Transcript overlay height cache

- [x] When the transcript overlay highlight cell changes, transcript row renderables stay alive so wrapped-height calculations remain cached across overlay redraws (`set_highlight_cell_keeps_cached_heights`).

### Double-Esc backtrack picker

- [x] The backtrack picker returns one `SelectionItem` per prior user prompt, oldest-first, with multi-line prompts collapsed to a single line (`backtrack_picker_items_show_one_prompt_per_line_oldest_first`).
- [x] Double Esc resolves to the picker-opening backtrack action and the picker parameter builder uses compact `ListSelectionView` parameters instead of the full transcript overlay (`backtrack_esc_action_opens_picker_on_second_empty_composer_escape`, `backtrack_picker_params_open_compact_searchable_newest_first_picker`).
- [x] The picker is searchable and initially scrolled to the newest prompt (`backtrack_picker_params_open_compact_searchable_newest_first_picker`).
- [x] The backtrack picker parameters use the taller per-view row cap constant (`backtrack_picker_params_open_compact_searchable_newest_first_picker`).
- [x] Selecting a row emits the existing backtrack selection event, and rollback tests preserve the selected prefill text while clearing image-only drafts (`backtrack_picker_item_action_sends_backtrack_selection`, `backtrack_selection_with_duplicate_history_targets_unique_turn`, `backtrack_remote_image_only_selection_clears_existing_composer_draft`).
- [x] Picker cancellation emits a cancel event, and cancel handling clears backtrack state (`backtrack_picker_cancel_sends_cancel_backtrack_selection`, `cancel_backtrack_selection_clears_backtrack_state`).

### Queued-turn notifications

- [x] When an active turn completes while a follow-up is queued, the TUI submits the queued follow-up without showing a redundant completion notification (`queued_follow_up_suppresses_agent_turn_complete_notification`).

### Terminal restore

- [x] Terminal-restore handling invokes the platform input-buffer flush hook (`restored_terminal_flushes_buffered_input`).

## How it works

- `docs/wiki/systems/tui-customization.md` (stub — not yet written).
- `docs/osso_fork.md` — fork-divergence index entry.

## Implementation inventory

- `codex-rs/config/src/types.rs` — `TuiConfig` struct; `strong_color` and `code_color` fields.
- `codex-rs/core/src/config/mod.rs` — config loading; hex-parsing helper wired to color fields.
- `codex-rs/tui/src/lib.rs` — TUI entry point; applies color config to markdown renderer; `codex_core::Config` import.
- `codex-rs/tui/src/pager_overlay.rs` — transcript/pager overlay; Up/Down/Esc key remap; height-cache logic.
- `codex-rs/tui/src/app_backtrack.rs` — backtrack state machine; double-Esc routing to picker; overlay navigation.
- `codex-rs/tui/src/app_backtrack_picker.rs` — builds `SelectionItem` list from `UserHistoryCell` slice; `one_line_prompt_label` helper.
- `codex-rs/tui/src/bottom_pane/list_selection_view.rs` — generic searchable list picker used by the backtrack picker.
- `codex-rs/tui/src/app_event.rs` — `ApplyBacktrackSelection` event variant.
- `codex-rs/tui/src/app/event_dispatch.rs` — dispatch path for backtrack picker selection.
- `codex-rs/tui/src/chatwidget.rs` — Up key handling for queued recall.
- `codex-rs/tui/src/tui.rs` — keyboard event flush on terminal restore.

## Tests asserting this spec

- `codex-rs/tui/src/app_backtrack.rs` — `tests::preview_overlay_routes_up_down_esc_and_enter`, `tests::idle_overlay_routes_esc_and_up_only` (overlay routing remaps).
- `codex-rs/tui/src/app_backtrack.rs` — `tests::backtrack_picker_params_open_compact_searchable_newest_first_picker`, `tests::backtrack_picker_cancel_sends_cancel_backtrack_selection` (double-Esc picker configuration and cancellation event).
- `codex-rs/tui/src/app/tests.rs` — `tests::backtrack_esc_action_opens_picker_on_second_empty_composer_escape`, `tests::cancel_backtrack_selection_clears_backtrack_state` (main-view double-Esc routing and cancel-state reset).
- `codex-rs/tui/src/app_backtrack_picker.rs` — `tests::backtrack_picker_items_show_one_prompt_per_line_oldest_first`, `tests::backtrack_picker_item_action_sends_backtrack_selection` (double-Esc picker item shape and row action).
- `codex-rs/tui/src/pager_overlay.rs` — `tests::pager_view_up_down_scroll_by_one_line`, `tests::transcript_overlay_closes_on_esc_not_legacy_pager_close_keys`, `tests::set_highlight_cell_keeps_cached_heights` (overlay navigation and transcript height-cache regressions).
- `codex-rs/tui/src/chatwidget/tests/slash_commands.rs` — `tests::queued_follow_up_suppresses_agent_turn_complete_notification`.
- `codex-rs/config/src/tui_colors.rs` — shared parser tests cover `#RRGGBB`, bare `RRGGBB`, and invalid values.
- `codex-rs/core/src/config/config_tests.rs` — config-load tests prove valid color values are preserved and invalid `strong_color`/`code_color` values fail.
- `codex-rs/tui/src/markdown_render.rs` — `markdown_styles_apply_configured_strong_and_code_colors` proves configured colors are applied to strong and inline-code styles.
- `codex-rs/tui/src/keymap.rs` — `tests::defaults_include_reassignable_main_surface_actions`.
- `codex-rs/tui/src/keymap_setup.rs` — `tests::picker_content_snapshot`, `tests::picker_all_tab_items_remain_searchable`.
- `codex-rs/tui/src/tui.rs` — `tests::restored_terminal_flushes_buffered_input`.
- `codex-rs/tui/src/snapshots/` — TUI snapshot suite (layout and status rendering changes including queued-message indicator).

## Validated with

- `just test -p codex-tui defaults_include_reassignable_main_surface_actions picker_content_snapshot picker_all_tab_items_remain_searchable`
- `just test -p codex-config parse_tui_hex_color_accepts_hash_and_bare_forms parse_tui_hex_color_rejects_invalid_values`
- `just test -p codex-core load_config_accepts_tui_markdown_hex_colors load_config_rejects_invalid_tui_strong_color load_config_rejects_invalid_tui_code_color`
- `just test -p codex-tui markdown_styles_apply_configured_strong_and_code_colors`
- `just test -p codex-tui app_backtrack pager_overlay`
- `just test -p codex-tui queued_follow_up_suppresses_agent_turn_complete_notification`
- `just test -p codex-tui restored_terminal_flushes_buffered_input`

## Out of scope

- None noted.
