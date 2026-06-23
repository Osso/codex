# Unified Exec Shell Tool

The fork publicly exposes only `exec_command` and `write_stdin`, both backed by `UnifiedExecHandler`. The deprecated `Feature::LegacyShellCompat` flag is gone, and the old aliases (`shell`, `container.exec`, `local_shell`, `shell_command`) are not exposed in the model-visible tool surface. Legacy handler source can remain registered as hidden internal compatibility plumbing and must not be reintroduced as public tools. Source lives primarily in `codex-rs/core/src/tools/` (spec registration in `spec_plan.rs`, handler in `handlers/shell_spec.rs`, runtime in `runtimes/shell.rs` and its submodules). See docs/osso_fork.md for the fork-divergence index; how it works belongs in docs/wiki/systems/unified-exec-shell-tool.md.

## What it must do

### Tool registration
- [x] The public tool registry exposes `exec_command` as the canonical shell tool (`shell_family_registers_visible_unified_exec_and_hidden_legacy_shell`, `unified_exec_public_surface_excludes_legacy_shell_aliases` in `codex-rs/core/src/tools/spec_plan_tests.rs`).
- [x] The public tool registry exposes `write_stdin` as the canonical stdin-injection tool (`shell_family_registers_visible_unified_exec_and_hidden_legacy_shell`, `unified_exec_public_surface_excludes_legacy_shell_aliases` in `codex-rs/core/src/tools/spec_plan_tests.rs`).
- [x] The model-visible tool surface does NOT expose `shell`, `container.exec`, `local_shell`, or `shell_command` as public tools (`unified_exec_public_surface_excludes_legacy_shell_aliases` in `codex-rs/core/src/tools/spec_plan_tests.rs`).
- [x] `Feature::LegacyShellCompat` does not exist and cannot be re-enabled (`unified_exec_removed_legacy_shell_symbols_stay_removed` in `codex-rs/core/src/tools/spec_plan_tests.rs`).
- [x] `ToolHandlerKind::Shell` and `ToolHandlerKind::ShellCommand` variants do not exist as public-facing kinds (`unified_exec_removed_legacy_shell_symbols_stay_removed` in `codex-rs/core/src/tools/spec_plan_tests.rs`).

### Parallel eligibility
- [x] Shell-family parallel eligibility applies to `exec_command`, not stateful `write_stdin` or hidden legacy shell aliases (`unified_exec_parallel_support_applies_only_to_exec_command_in_shell_family` in `codex-rs/core/src/tools/spec_plan_tests.rs`).

### Internal plumbing preservation
- [x] Legacy handler source may remain as hidden internal plumbing but must not appear in the public/model-visible tool list (`shell_family_registers_visible_unified_exec_and_hidden_legacy_shell` in `codex-rs/core/src/tools/spec_plan_tests.rs`).

## How it works

- `docs/wiki/systems/unified-exec-shell-tool.md` (stub — not yet written).
- `docs/osso_fork.md` — fork-divergence index entry.

## Implementation inventory

- `codex-rs/core/src/tools/spec_plan.rs` — registers only `UnifiedExec`-backed tools publicly; omits legacy aliases.
- `codex-rs/core/src/tools/handlers/shell_spec.rs` — `UnifiedExecHandler` implementation.
- `codex-rs/core/src/tools/runtimes/shell.rs` — shell runtime core.
- `codex-rs/core/src/tools/runtimes/shell/unix_escalation.rs` — Unix privilege escalation support.
- `codex-rs/core/src/tools/runtimes/shell/zsh_fork_backend.rs` — zsh-based shell backend.
- `codex-rs/core/src/tools/spec_plan_tests.rs` — tests asserting correct tool registration and parallel eligibility.
- `codex-rs/core/src/tools/parallel.rs` — parallel-eligibility list narrowed to three names.

## Tests asserting this spec

- `codex-rs/core/src/tools/spec_plan_tests.rs` — `unified_exec_parallel_support_applies_only_to_exec_command_in_shell_family` (asserts shell-family parallel eligibility).
- `codex-rs/core/src/tools/spec_plan_tests.rs` — `shell_family_registers_visible_unified_exec_and_hidden_legacy_shell`
- `codex-rs/core/src/tools/spec_plan_tests.rs` — `unified_exec_public_surface_excludes_legacy_shell_aliases`
- `codex-rs/core/src/tools/spec_plan_tests.rs` — `unified_exec_removed_legacy_shell_symbols_stay_removed`

## Validated with

- `just test -p codex-core unified_exec_parallel_support_applies_only_to_exec_command_in_shell_family shell_family_registers_visible_unified_exec_and_hidden_legacy_shell unified_exec_public_surface_excludes_legacy_shell_aliases unified_exec_removed_legacy_shell_symbols_stay_removed`

## Known gaps (current cycle)

HIGH. Upstream still ships the legacy shell aliases. After a rebase: keep `Feature::LegacyShellCompat` gone, keep `ToolHandlerKind::{Shell,ShellCommand}` variants gone, keep `spec_plan.rs` from publicly registering the old aliases, and trim the parallel-eligibility list back to the three current names.

## Out of scope

- Re-exposing legacy shell aliases as public tools.
