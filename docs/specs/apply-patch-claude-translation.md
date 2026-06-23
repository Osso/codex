# Apply-Patch → Claude Write Translation

Existing hook binaries wired to pre-tool-use and post-tool-use events expect the Claude `Write` tool payload shape (`{ file_path, content }`). Codex emits `apply_patch` instead. This fork adds a translation layer in `codex-rs/hooks/src/events/common.rs` that detects single-file `apply_patch` inputs and synthesizes the `Write`-compatible shape so those hook scripts work without modification. See docs/osso_fork.md for the fork-divergence index; how it works belongs in docs/wiki/systems/apply-patch-claude-translation.md.

## What it must do

### Detection and translation

- [x] When a `PreToolUse` event carries `tool_name = "apply_patch"` and a single-file update patch produces file content, the hook receives a synthesized `{ file_path, content }` input matching the Claude `Write` tool shape; the shared translator also covers single-file add patches (`command_input_translates_single_file_apply_patch_for_claude_write_hooks`, `single_file_apply_patch_add_is_translated_to_write_input`).
- [x] When a `PostToolUse` event carries `tool_name = "apply_patch"` and a single-file update patch produces file content, the same translation applies (`command_input_translates_single_file_apply_patch_for_claude_write_hooks` in `codex-rs/hooks/src/events/post_tool_use.rs`).
- [x] Single-file delete patches are intentionally not translated because there is no Claude `Write` payload with replacement content (`single_file_apply_patch_delete_is_not_translated` in `codex-rs/hooks/src/events/common.rs`).
- [x] Multi-file `apply_patch` inputs are intentionally not translated by the shared translator; hooks receive the raw `apply_patch` input unchanged (`multi_file_apply_patch_input_is_not_translated` in `codex-rs/hooks/src/events/common.rs`).

### Matcher inputs

- [x] Matcher input construction keeps the canonical `tool_name` (`"apply_patch"`) before the command input is translated to the Claude `Write` payload shape (`matcher_inputs_keep_canonical_tool_name_first` in `codex-rs/hooks/src/events/common.rs`).

## How it works

- `docs/wiki/systems/apply-patch-claude-translation.md` (stub — not yet written).
- `docs/osso_fork.md` — fork-divergence index entry.

## Implementation inventory

- `codex-rs/hooks/src/events/common.rs` — `apply_patch_tool_input` translation function; matcher utilities shared across events.
- `codex-rs/hooks/src/events/pre_tool_use.rs` — calls translation before serialising command input for pre-tool-use hooks.
- `codex-rs/hooks/src/events/post_tool_use.rs` — calls translation before serialising command input for post-tool-use hooks.

## Tests asserting this spec

- `codex-rs/hooks/src/events/pre_tool_use.rs` — `command_input_translates_single_file_apply_patch_for_claude_write_hooks`
- `codex-rs/hooks/src/events/post_tool_use.rs` — `command_input_translates_single_file_apply_patch_for_claude_write_hooks`
- `codex-rs/hooks/src/events/common.rs` — `single_file_apply_patch_add_is_translated_to_write_input`, `single_file_apply_patch_delete_is_not_translated`, `multi_file_apply_patch_input_is_not_translated`, `matcher_inputs_keep_canonical_tool_name_first`

## Validated with

- `just test -p codex-hooks command_input_translates_single_file_apply_patch_for_claude_write_hooks single_file_apply_patch_add_is_translated_to_write_input single_file_apply_patch_delete_is_not_translated multi_file_apply_patch_input_is_not_translated matcher_inputs_keep_canonical_tool_name_first`

## Known gaps (current cycle)

If upstream changes the `apply_patch` tool input schema (e.g. moves from command string to structured form), the translator must be updated. Multi-file patches are intentionally not translated — do not silently "fix" this.

## Out of scope

- Multi-file patch translation.
