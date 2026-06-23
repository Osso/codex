# Worktree Startup Option

The `-w`/`--worktree <NAME>` startup flag creates or reuses a sibling Git worktree before launching TUI or exec mode, letting fork work begin in an isolated checkout without manual `git worktree` setup. New worktrees are created from `origin/master` and named after the provided value. The flag is wired through shared CLI option structs (`codex-rs/utils/cli/src/shared_options.rs`) into both binary entry points (`codex-rs/cli/src/main.rs`, `codex-rs/exec/src/lib.rs`), with the worktree lifecycle logic isolated in `codex-rs/git-utils/src/worktree.rs`. TUI startup in `codex-rs/tui/src/lib.rs` receives the resolved worktree path. See docs/osso_fork.md for the fork-divergence index; how it works belongs in docs/wiki/systems/worktree-startup-option.md.

## What it must do

### CLI surface
- [x] Accept `-w`/`--worktree <NAME>` as a flag on both `codex` and `codex-exec` binaries (`worktree_flag_parses_for_interactive`, `worktree_long_flag_parses_for_interactive`, `parses_worktree_flag`, `parses_long_worktree_flag`).

### Worktree resolution
- [x] If a worktree named `<NAME>` already exists as a sibling directory, reuse it without re-creating (`reuses_existing_worktree_directory`).
- [x] If no such worktree or local branch exists, create a new branch named `<NAME>` from `origin/master` (`creates_sibling_worktree_from_origin_master`, `creates_sibling_worktree_from_origin_master_even_when_local_head_diverged`).

### Startup integration
- [x] TUI startup worktree resolution returns the resolved worktree path as the startup working directory (`startup_worktree_option_sets_tui_cwd_to_resolved_worktree`).
- [x] Exec mode startup worktree resolution returns the resolved worktree path as the startup working directory (`startup_worktree_option_sets_exec_cwd_to_resolved_worktree`).

## How it works

- `docs/wiki/systems/worktree-startup-option.md` (stub — not yet written).
- `docs/osso_fork.md` — fork-divergence index entry.

## Implementation inventory

- `codex-rs/utils/cli/src/shared_options.rs` — defines the shared `-w`/`--worktree` CLI option struct used by both binaries.
- `codex-rs/git-utils/src/worktree.rs` — worktree creation and reuse logic.
- `codex-rs/cli/src/main.rs` — passes worktree option into TUI startup.
- `codex-rs/tui/src/lib.rs` — receives resolved worktree path at TUI init.
- `codex-rs/exec/src/lib.rs` — receives resolved worktree path at exec init.

## Tests asserting this spec

- `codex-rs/exec/src/cli_tests.rs` — `parses_worktree_flag`, `parses_long_worktree_flag`: assert `-w feature-a` and `--worktree feature-a` are parsed and stored correctly.
- `codex-rs/cli/src/main.rs` — `worktree_flag_parses_for_interactive`, `worktree_long_flag_parses_for_interactive`: assert `codex -w feature-a` and `codex --worktree feature-a` are parsed for interactive startup.
- `codex-rs/cli/src/main.rs` — `root_worktree_flag_is_inherited_by_exec`: asserts the root `-w` option is inherited by the exec subcommand.
- `codex-rs/git-utils/src/worktree.rs` — `creates_sibling_worktree_from_origin_master`, `creates_sibling_worktree_from_origin_master_even_when_local_head_diverged`: assert a missing named worktree is created from `origin/master`, not from local `HEAD`.
- `codex-rs/git-utils/src/worktree.rs` — `reuses_existing_worktree_directory`: asserts an existing sibling worktree is reused.
- `codex-rs/tui/src/worktree_startup_tests.rs` — `startup_worktree_option_sets_tui_cwd_to_resolved_worktree`: asserts TUI startup resolves `--worktree` into the launch cwd.
- `codex-rs/exec/src/worktree_startup_tests.rs` — `startup_worktree_option_sets_exec_cwd_to_resolved_worktree`: asserts exec startup resolves `--worktree` into the launch cwd.

## Validated with

- `just test -p codex-exec startup_worktree_option_sets_exec_cwd_to_resolved_worktree parses_worktree_flag parses_long_worktree_flag`
- `just test -p codex-tui startup_worktree_option_sets_tui_cwd_to_resolved_worktree`
- `just test -p codex-git-utils worktree`
- `just test -p codex-cli worktree_flag_parses_for_interactive worktree_long_flag_parses_for_interactive root_worktree_flag_is_inherited_by_exec`

## Known gaps (current cycle)

Medium. Shared CLI option plumbing and TUI/exec startup are active upstream surfaces; keep the behavior isolated in git-utils and re-check both binary entry points after merge resolution.

## Out of scope

- None noted.
