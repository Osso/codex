# Skip PWD from Shell Environment

When exporting the shell environment to child processes, `PWD` is stripped from the exported variable set. A stale `PWD` leaks working-directory state from the parent codex process into spawned shells and confuses path-sensitive tools that trust `PWD` over the kernel's notion of the current directory. Source lives in `codex-rs/protocol/src/shell_environment.rs`, with regression tests in `codex-rs/core/src/exec_env_tests.rs`. See docs/osso_fork.md for the fork-divergence index; how it works belongs in docs/wiki/systems/skip-pwd-shell-env.md.

## What it must do

### Environment export filtering
- [x] `PWD` is excluded from the environment variable set exported to child shell processes (`test_excludes_pwd_state` in `codex-rs/core/src/exec_env_tests.rs`).
- [x] Default excludes behaviour strips `PWD` even when the caller does not explicitly list it (`test_core_inherit_with_default_excludes_enabled` in `codex-rs/core/src/exec_env_tests.rs`).
- [x] The exclusion applies regardless of case on case-insensitive platforms (`test_excludes_pwd_case_insensitively_on_windows` in `codex-rs/core/src/exec_env_tests.rs`).

### Correctness
- [x] Other path-related variables covered by the regression tests (`PATH`, `HOME`) are not inadvertently stripped by the same logic (`test_excludes_pwd_state` and `test_core_inherit_with_default_excludes_enabled` in `codex-rs/core/src/exec_env_tests.rs`).
- [x] A caller-supplied `PWD` override is dropped from the constructed child environment so process cwd remains authoritative (`test_pwd_set_override_is_dropped_so_os_cwd_is_authoritative` in `codex-rs/core/src/exec_env_tests.rs`).

## How it works

- `docs/wiki/systems/skip-pwd-shell-env.md` (stub — not yet written).
- `docs/osso_fork.md` — fork-divergence index entry.

## Implementation inventory

- `codex-rs/protocol/src/shell_environment.rs` — environment construction logic; strips `PWD` before export.
- `codex-rs/core/src/exec_env_tests.rs` — regression tests covering the exclusion behaviour.

## Tests asserting this spec

- `codex-rs/core/src/exec_env_tests.rs` — `test_excludes_pwd_state` (direct regression for PWD exclusion).
- `codex-rs/core/src/exec_env_tests.rs` — `test_core_inherit_with_default_excludes_enabled` (default-excludes path covers PWD).
- `codex-rs/core/src/exec_env_tests.rs` — `test_pwd_set_override_is_dropped_so_os_cwd_is_authoritative` (prevents overrides from reintroducing stale PWD).
- `codex-rs/core/src/exec_env_tests.rs` — `test_excludes_pwd_case_insensitively_on_windows` (Windows-only case-insensitive PWD exclusion).

## Validated with

- `just test -p codex-core test_excludes_pwd_state test_core_inherit_with_default_excludes_enabled test_pwd_set_override_is_dropped_so_os_cwd_is_authoritative test_excludes_pwd_case_insensitively_on_windows`

## Known gaps (current cycle)

Low — 16-line change plus tests.

## Out of scope

- None noted.
