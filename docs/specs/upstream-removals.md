# Aggressive upstream-feature removals

The fork has subtracted ~170K lines of upstream code that the OSS Linux-only fork doesn't ship. Unlike conventional feature flags, these deletions are not expressed as configuration — the code simply does not exist in the fork tree. Each rebase reintroduces all of it because upstream continues to develop these subsystems. Source touched by this feature is the workspace/build configuration, feature registry tests, and retained local docs listed in `Implementation inventory`. See `docs/osso_fork.md` for the full fork-divergence index.

> **AUTHORITY NOTE (2026-06-21):** the per-item commit SHAs below reference a PRE-REBASE fork lineage and are NOT ancestors of the current fork parent (`1a74b0cc7f`) — verified for every cited SHA. Do NOT rely on them (cherry-pick will fail). The authoritative source of "what the fork ships" is the **fork-parent tree state itself** (`git show 1a74b0cc7f:codex-rs/<path>` / `git ls-tree`), not these SHAs and not the prose. Some prose is also aspirational and contradicts the actual fork-parent tree (see `chatgpt`/`otel` below, and the `BUILD.bazel`/`sdk/python` items which the fork only *partially* removed). Reconcile against the tree, not the words.

## What it must do

### Build infrastructure removed

- [x] Root Bazel workspace files, Bazel workflows/actions, `patches/`, and `third_party/v8/` stay removed (`removed_upstream_crates_and_tools_stay_absent`, `removed_path_list_matches_fork_parent_tree_state`). The fork-parent tree still contains nested crate `BUILD.bazel` files, so those are not a removal invariant.
- [x] TypeScript SDK package and `sdk.yml` workflow stay removed (`removed_upstream_crates_and_tools_stay_absent`, `removed_path_list_matches_fork_parent_tree_state`). SDK note: the fork-parent tree keeps `sdk/python` and `sdk/python-runtime`, so those are not removal invariants.
- [x] `argument-comment-lint` Dylint tool and CI wiring stay removed (`removed_upstream_crates_and_tools_stay_absent`, `argument_comment_lint_ci_wiring_stays_removed`; commit `c89a4c527b`; re-removed post-merge `994fde2f8a`).
- [x] `shell-tool-mcp/` stub stays removed (`removed_upstream_crates_and_tools_stay_absent`, `removed_crate_dependencies_stay_absent_from_manifests`; commit `16386babdc`).

### Workspace crates removed

- [x] `responses-api-proxy` crate stays removed (`removed_upstream_crates_and_tools_stay_absent`, `removed_crate_dependencies_stay_absent_from_manifests`; commit `1972aa32dc`).
- [x] `cloud-tasks`, `cloud-tasks-client`, `cloud-tasks-mock-client` crates stay removed (`removed_upstream_crates_and_tools_stay_absent`, `removed_crate_dependencies_stay_absent_from_manifests`; commit `3ea96713f2`).
Realtime note: the fork-parent tree keeps core/app-server realtime protocol and conversation code. Do not treat realtime as a blanket removal without a fresh fork-parent comparison.
- [x] `windows-sandbox-rs` crate and the known upstream Windows sandbox paths (`core/src/windows_sandbox.rs`, `core/src/windows_sandbox/`) stay removed (`removed_upstream_crates_and_tools_stay_absent`, `removed_crate_dependencies_stay_absent_from_manifests`, `removed_fork_feature_variants_stay_absent`; commits `fb67fde605`, `b6883dda50`).
- [x] `lmstudio` crate stays removed (`removed_upstream_crates_and_tools_stay_absent`, `removed_crate_dependencies_stay_absent_from_manifests`; commit `46627d46a0`).
ChatGPT note: the fork parent `1a74b0cc7f` keeps the `chatgpt` crate; this was never actually removed in the fork. Not a regression to re-remove. (commit `b0959759a0` not in fork ancestry)
- [x] TUI ChatGPT connector listing source stays removed; `codex-rs/tui/src/chatwidget/connectors.rs` must stay absent and connector refresh/prefetch stays inert even when enabled/authenticated (`removed_upstream_crates_and_tools_stay_absent`, `apps_ui_stays_removed_even_when_enabled_and_authenticated`; commit `3f2215deff`).
- [x] `/collab` stays removed from the TUI slash-command surface, including enum parsing, built-in command listing, and fuzzy slash matching. This teardown is limited to the direct collaboration-mode slash command; Plan mode and subagent collaboration internals stay owned by their feature specs. (`collab_command_is_removed`)
- [x] `mcp-server` (Codex-as-MCP-server, inverse of codex-mcp) crate stays removed (`removed_upstream_crates_and_tools_stay_absent`, `removed_crate_dependencies_stay_absent_from_manifests`; commit `c17284cbdc`).
- [x] Feedback compatibility surfaces return success and avoid the selected upstream network-client dependencies checked by the removal test (`feedback_and_analytics_stay_noop_compatibility_surfaces`; commits `4d5cce1b35`, `59084856f0`).
Feedback rebase guidance (user, 2026-06-21): if a rebase reintroduces the full feedback crate, strip the upload/diagnostics implementation back to inert no-ops instead of preserving upstream's feedback data model. The goal is zero feedback egress, not API parity with upstream.
OTel note: the fork parent `1a74b0cc7f` keeps the full `otel` crate as a workspace member. Not a regression to re-remove. (commit `5d0c63fd45` not in fork ancestry)
- [x] `cloud-requirements` crate stays removed (`removed_upstream_crates_and_tools_stay_absent`, `removed_crate_dependencies_stay_absent_from_manifests`; commit `f17766b20e`).
Amazon Bedrock note: the fork-parent tree keeps the model-provider Bedrock implementation; only the old standalone `aws-auth` crate appears to be a removal candidate.
- [x] `analytics` crate stays reduced to the dependency and type-surface invariants checked by the removal test (`feedback_and_analytics_stay_noop_compatibility_surfaces`; commit `f2e7ab2a46`).
Analytics rebase guidance (user, 2026-06-21): if a rebase reintroduces the full analytics pipeline (client/events/reducer), strip it back to inert no-ops instead of reproducing upstream's analytics data model (`TurnProfile`, the `CodexErrKind` taxonomy, `GuardianReviewSessionAnalyticsParams`, etc.). The goal is zero telemetry egress, not API parity with upstream.
- [x] `rollout-trace` stays disabled at the workspace boundary: `codex-core` uses its in-tree no-op shim and does not depend on the standalone `codex-rollout-trace` crate (`rollout_trace_stays_noop_in_core_without_standalone_crate`; commits `af03000a8a`, `95e180c2ac`; re-applied post-merge `ee0c349dee`).
Exec-server note: the fork-parent tree keeps `codex-rs/exec-server`; do not treat it as a removal invariant without a fresh fork-parent comparison.

### Feature flags removed

- [x] `RemoteModels` feature flag stays removed (`removed_fork_feature_variants_stay_absent`; commit `cf84f8b07a`).
- [x] `WebSearchRequest` and `WebSearchCached` legacy flags stay deprecated and disabled by default, while `SearchTool` stays removed (`fork_web_search_feature_flags_stay_disabled_or_removed`; commit `f5249a4570`).
- [x] `UseLegacyLandlock` feature flag stays removed (`removed_fork_feature_variants_stay_absent`; commit `6a713150b7`).
- [x] `LegacyMultiAgentV1` feature flag stays removed (`removed_fork_feature_variants_stay_absent`; commit `583ed3144a`).
- [x] `LegacyShellCompat` feature flag stays removed (`removed_fork_feature_variants_stay_absent`; commit `b1c1c6e350`).
- [x] `Sqlite`, `WindowsSandbox`, and `WindowsSandboxElevated` feature flags stay removed (`removed_fork_feature_variants_stay_absent`; commit `251ea266ff`).

> **Merge regression (2026-06-21, branch `merge-upstream-main`):** the upstream merge
> reintroduced `WindowsSandbox`, `WindowsSandboxElevated`, `Sqlite`, `RemoteModels`, and
> `UseLegacyLandlock` as `Feature` enum variants **without `FeatureSpec` registry entries**,
> and dropped the specs for the kept fork features `ChildAgentsMd` and
> `ResponsesWebsocketResponseProcessed`. A specless variant makes `Feature::info()` hit
> `unreachable!()` the first time it is queried, so the `codex` binary compiled but
> **panicked at startup** (`missing FeatureSpec for WindowsSandboxElevated`) — invisible to
> `cargo check --all-targets`. The merge also re-removed `core/src/windows_sandbox*.rs` and
> the tui windows-sandbox prompts, duplicated the `TerminalResizeReflow` spec
> (fork: `Stage::Experimental`; upstream: `Stage::Removed`), and pulled stale upstream tests.
> All re-removed; the kept `windows-sandbox` crate, app-server v2 protocol/processor, and
> `core/tests/suite/windows_sandbox.rs` were preserved. Guarded by
> `features::tests::every_feature_has_exactly_one_spec`, which turns this whole class of
> regression into a CI failure instead of a runtime panic.

### Workspace plumbing changes

- [x] `default-members = ["cli"]` remains set in workspace `Cargo.toml` so `cargo build` only touches the shipped binary (`workspace_default_member_and_dev_profile_stay_fork_tuned`).
- [x] `mold` linker, `target-cpu=native`, and `share-generics=y` remain configured in `codex-rs/.cargo/config.toml` (`local_cargo_config_keeps_linux_fast_linker_settings`).
- [x] Dev profile keeps `debug = "line-tables-only"` and `split-debuginfo = "unpacked"` (`workspace_default_member_and_dev_profile_stay_fork_tuned`).
- [x] `docs/gpt-5.4-underperformance-fix.md` remains present alongside the local cargo config checks (`local_cargo_config_keeps_linux_fast_linker_settings`).

(These are removal invariants; keep `[x]` only while a real test asserts the removal stays removed.)

### Rebase peripheral-feature decisions

Treat these entries as the current "fork does not ship this" decisions when a
rebase reintroduces the path or an upstream feature built on top of it:

- `MODULE.bazel` — remove: Bazel workspace infrastructure is not shipped.
- `MODULE.bazel.lock` — remove: Bazel workspace infrastructure is not shipped.
- `.bazelrc` — remove: Bazel workspace infrastructure is not shipped.
- `.bazelversion` — remove: Bazel workspace infrastructure is not shipped.
- `BUILD.bazel` — remove: root Bazel workspace infrastructure is not shipped.
- `defs.bzl` — remove: Bazel workspace infrastructure is not shipped.
- `rbe.bzl` — remove: Bazel remote-build infrastructure is not shipped.
- `workspace_root_test_launcher.bat.tpl` — remove: Bazel test launcher infrastructure is not shipped.
- `workspace_root_test_launcher.sh.tpl` — remove: Bazel test launcher infrastructure is not shipped.
- `patches` — remove: upstream V8/Bazel patch plumbing is not shipped.
- `third_party/v8` — remove: vendored V8 tree is not shipped.
- `.github/workflows/bazel.yml` — remove: Bazel CI is not shipped.
- `.github/workflows/rusty-v8-release.yml` — remove: rusty-v8 release CI is not shipped.
- `.github/workflows/v8-canary.yml` — remove: V8 canary CI is not shipped.
- `.github/workflows/Dockerfile.bazel` — remove: Bazel CI image is not shipped.
- `.github/actions/setup-bazel-ci` — remove: Bazel CI action is not shipped.
- `.github/actions/setup-rusty-v8-musl` — remove: rusty-v8 release CI action is not shipped.
- `.github/actions/prepare-bazel-ci` — remove: Bazel CI action is not shipped.
- `.github/workflows/sdk.yml` — remove: SDK release workflow is not shipped.
- `sdk/typescript` — remove: TypeScript SDK package is not shipped.
- `argument-comment-lint` — remove: Dylint tool is not shipped.
- `codex-rs/argument-comment-lint` — remove: Dylint tool is not shipped.
- `shell-tool-mcp` — remove: shell-tool MCP stub is not shipped.
- `codex-rs/shell-tool-mcp` — remove: shell-tool MCP stub is not shipped.
- `codex-rs/responses-api-proxy` — remove: responses proxy crate is not shipped.
- `codex-rs/cloud-tasks` — remove: cloud-tasks crate family is not shipped.
- `codex-rs/cloud-tasks-client` — remove: cloud-tasks crate family is not shipped.
- `codex-rs/cloud-tasks-mock-client` — remove: cloud-tasks crate family is not shipped.
- `codex-rs/realtime-webrtc` — remove: standalone realtime WebRTC crate is not shipped.
- `codex-rs/windows-sandbox-rs` — remove: Windows sandbox crate is not shipped.
- `codex-rs/core/src/windows_sandbox.rs` — remove: Windows sandbox implementation is not shipped.
- `codex-rs/core/src/windows_sandbox` — remove: Windows sandbox implementation directory is not shipped.
- `codex-rs/tui/src/chatwidget/connectors.rs` — remove: ChatGPT Apps connector listing UI is not shipped.
- `/collab` TUI slash command — remove: direct collaboration-mode switching is not shipped as a slash command; retained Plan mode and subagent collaboration internals are not part of this removal.
- `codex-rs/lmstudio` — remove: LM Studio crate is not shipped.
- `codex-rs/mcp-server` — remove: standalone MCP server crate is not shipped.
- `codex-rs/cloud-requirements` — remove: cloud requirements crate is not shipped.
- `codex-rs/aws-auth` — remove: AWS auth crate is not shipped.
- `codex-rs/bedrock` — remove: standalone Bedrock crate is not shipped.

## How it works

- `docs/wiki/systems/upstream-removals.md` — stub, not yet written.
- `docs/osso_fork.md` — fork-divergence index entry.

## Implementation inventory

- `codex-rs/Cargo.toml` — workspace membership and default build target policy.
- `codex-rs/.cargo/config.toml` — local build and linker settings retained by the fork.
- `codex-rs/tui/src/slash_command.rs` — slash-command enum and built-in command list that keep removed commands unavailable.
- `codex-rs/tui/src/bottom_pane/slash_commands.rs` — built-in slash-command resolver that keeps removed commands unavailable.
- `codex-rs/features/src/tests.rs` — feature/spec guard that catches duplicated or reintroduced feature variants.
- `docs/gpt-5.4-underperformance-fix.md` — retained local model-instruction benchmark note.
- `docs/osso_fork.md` — fork-divergence index for removed upstream subsystems.

## Tests asserting this spec

- `codex-rs/features/src/tests.rs` — `every_feature_has_exactly_one_spec`: catches reintroduced or duplicated `Feature` variants.
- `codex-rs/features/src/removed_fork_features_tests.rs` — `removed_fork_feature_variants_stay_absent`: guards fork-removed feature variants; `fork_web_search_feature_flags_stay_disabled_or_removed`: guards legacy web-search feature state.
- `codex-rs/core/tests/suite/upstream_removals.rs` — guards removed peripheral crate/tool paths against current tree and fork-parent tree state, removed `argument-comment-lint` workflow wiring, explicit rebase removal decisions in this spec, removed crate dependency keys across Cargo manifests, workspace default/profile/linker/doc invariants, no-op analytics/feedback compatibility surfaces (`feedback_and_analytics_stay_noop_compatibility_surfaces`), and rollout-trace no-op behavior.
- `codex-rs/tui/src/slash_command.rs` — `collab_command_is_removed`: guards `/collab` against reappearing as a parsed enum variant or built-in slash command.
- `codex-rs/tui/src/bottom_pane/slash_commands.rs` — `collab_command_is_removed`: guards `/collab` against reappearing as a built-in or fuzzy-matched slash command.
- `codex-rs/tui/src/chatwidget/tests/popups_and_settings.rs` — `apps_ui_stays_removed_even_when_enabled_and_authenticated`: guards the removed ChatGPT Apps listing UI.

## Validated with

- `just test -p codex-core removed_upstream_crates_and_tools_stay_absent argument_comment_lint_ci_wiring_stays_removed feedback_and_analytics_stay_noop_compatibility_surfaces`
- `just test -p codex-tui collab_command_is_removed`
- `just test -p codex-tui apps_ui_stays_removed_even_when_enabled_and_authenticated`
- `just test -p codex-features`
- `cargo run -p codex-cli --bin codex -- --version`

## Known gaps (current cycle)

No open gaps. Rebase-time process reminders are captured by the `Validated with`
commands above and by the removal-decision inventory in `What it must do`.

## Out of scope

- None noted.
