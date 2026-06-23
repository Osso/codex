# Deploy and Branding

The fork ships a `deploy.sh` at the repo root that builds and installs the `codex` binary locally with an `-osso` version suffix, independent of upstream release machinery. It separates `CODEX_CLI_VERSION` (plain semver, used for update checks) from `CODEX_CLI_DISPLAY_VERSION` (e.g. `0.131.0-alpha.8-osso`, shown in user-facing version displays), ensuring update-check logic remains compatible with upstream while local builds are visually distinguishable. Branding constants live in `codex-rs/tui/src/version.rs`; the update-check consumer is `codex-rs/tui/src/updates.rs`; the CLI version display point is `codex-rs/cli/src/main.rs`. Release profile tuning in `codex-rs/Cargo.toml` trades smaller binaries for faster local iteration. See docs/osso_fork.md for the fork-divergence index; how it works belongs in docs/wiki/systems/deploy-and-branding.md.

## What it must do

### Build and install
- [x] `deploy.sh` contains the locked release build command for `codex-cli` from the workspace root (`deploy_script_builds_release_cli_locked_from_workspace_and_installs_to_install_root_bin`).
- [x] `deploy.sh` contains the install step that places the built binary into `$CODEX_INSTALL_ROOT/bin` (`deploy_script_builds_release_cli_locked_from_workspace_and_installs_to_install_root_bin`).

### Branding split
- [x] `CODEX_CLI_VERSION` is plain semver (no suffix) and is what update checks use (`cli_version_is_plain_semver_for_update_checks`).
- [x] `CODEX_CLI_DISPLAY_VERSION` equals `CODEX_CLI_VERSION` with the `-osso` suffix appended (`display_version_keeps_local_branding`).
- [x] CLI version output uses `CODEX_CLI_DISPLAY_VERSION` (`cli_uses_display_version_for_version_output`).
- [x] Update-check logic uses `CODEX_CLI_VERSION`, not the display version (`update_checks_use_plain_cli_version_not_display_version`).

### Release profile
- [x] LTO is disabled in the `release` profile in `codex-rs/Cargo.toml` to speed up local builds (`release_profile_keeps_fast_local_build_settings`).
- [x] `codegen-units` in the `release` profile is raised to 4 (`release_profile_keeps_fast_local_build_settings`).

## How it works

- `docs/wiki/systems/deploy-and-branding.md` (stub — not yet written).
- `docs/osso_fork.md` — fork-divergence index entry.

## Implementation inventory

- `deploy.sh` — builds and installs the local fork binary.
- `codex-rs/tui/src/version.rs` — defines `CODEX_CLI_VERSION` and `CODEX_CLI_DISPLAY_VERSION`.
- `codex-rs/cli/src/main.rs` — display point for version string.
- `codex-rs/tui/src/updates.rs` — update-check consumer; must use `CODEX_CLI_VERSION`.
- `codex-rs/Cargo.toml` — release profile LTO and codegen-units tuning.
- `announcement_tip.toml` — may reference version; review on each upstream bump.

## Tests asserting this spec

- `codex-rs/tui/src/version.rs` — `cli_version_is_plain_semver_for_update_checks`: asserts `CODEX_CLI_VERSION` parses as plain semver.
- `codex-rs/tui/src/version.rs` — `display_version_keeps_local_branding`: asserts `CODEX_CLI_DISPLAY_VERSION` equals `{CODEX_CLI_VERSION}-osso`.
- `codex-rs/tui/src/version.rs` — `update_checks_use_plain_cli_version_not_display_version`: asserts update-check code references `CODEX_CLI_VERSION` and not `CODEX_CLI_DISPLAY_VERSION`.
- `codex-rs/tui/src/version.rs` — `release_profile_keeps_fast_local_build_settings`: asserts release profile `lto = false` and `codegen-units = 4`.
- `codex-rs/cli/src/deploy_branding_tests.rs` — `cli_uses_display_version_for_version_output`: asserts CLI version output uses the TUI display version.
- `codex-rs/cli/src/deploy_branding_tests.rs` — `deploy_script_builds_release_cli_locked_from_workspace_and_installs_to_install_root_bin`: asserts deploy script enters the workspace, builds locked release `codex-cli`, and installs into `$CODEX_INSTALL_ROOT/bin`.

## Validated with

- `just test -p codex-cli deploy_branding`
- `just test -p codex-tui version`

## Known gaps (current cycle)

Medium. Every upstream version bump will conflict with the branding split; walk through `version.rs` manually each time.

## Out of scope

- None noted.
