# Aggressive upstream-feature removals

The fork has subtracted ~170K lines of upstream code that the OSS Linux-only fork doesn't ship. Unlike conventional feature flags, these deletions are not expressed as configuration — the code simply does not exist in the fork tree. Each rebase reintroduces all of it because upstream continues to develop these subsystems. Source touched by this feature is the workspace/build configuration, feature registry tests, and retained local docs listed in `Implementation inventory`. See `docs/osso_fork.md` for the full fork-divergence index.

> **AUTHORITY NOTE (2026-06-21):** the per-item commit SHAs below reference a PRE-REBASE fork lineage and are NOT ancestors of the current fork parent (`1a74b0cc7f`) — verified for every cited SHA. Do NOT rely on them (cherry-pick will fail). The authoritative source of "what the fork ships" is the **fork-parent tree state itself** (`git show 1a74b0cc7f:codex-rs/<path>` / `git ls-tree`), not these SHAs and not the prose. Some prose is also aspirational and contradicts the actual fork-parent tree (see `chatgpt`/`otel` below, and the `BUILD.bazel`/`sdk/python` items which the fork only *partially* removed). Reconcile against the tree, not the words.

## What it must do

### Build infrastructure removed

- [ ] Bazel build system stays removed: `MODULE.bazel`, `MODULE.bazel.lock`, `.bazelrc`, `.bazelversion`, root `BUILD.bazel`, `defs.bzl`, `rbe.bzl`, `workspace_root_test_launcher.{bat,sh}.tpl`, all 99 nested `BUILD.bazel` files, all 27 patches in `patches/`, `bazel.yml` / `rusty-v8-release.yml` / `v8-canary.yml` / `Dockerfile.bazel` workflows, `setup-bazel-ci` / `setup-rusty-v8-musl` / `prepare-bazel-ci` actions, `third_party/v8/`. (commit `16386babdc`; the merge reintroduced `bazel/`, `third_party/v8/`, `patches/`, and nested `BUILD.bazel` files — `bazel/`+`third_party/v8/`+`patches/` re-removed post-merge `994fde2f8a`; nested `BUILD.bazel` + `sdk/python*` still pending)
- [ ] SDK packages stay removed: `sdk/python`, `sdk/python-runtime`, `sdk/typescript`, `sdk.yml` workflow, codex-sdk package path in `codex-cli/scripts/build_npm_package.py`. (commit `16386babdc`; **merge reintroduced `sdk/python` + `sdk/python-runtime` — still pending re-removal**)
- [ ] `argument-comment-lint` Dylint tool and its 4 workflows stay removed. (commit `c89a4c527b`; re-removed post-merge `994fde2f8a`)
- [ ] `shell-tool-mcp/` stub stays removed. (commit `16386babdc`)

### Workspace crates removed

- [ ] `responses-api-proxy` crate stays removed. (commit `1972aa32dc`)
- [ ] `cloud-tasks`, `cloud-tasks-client`, `cloud-tasks-mock-client` crates stay removed. (commit `3ea96713f2`)
- [ ] `realtime-webrtc` crate and voice/audio TUI stay removed. (commit `314426231e`)
- [ ] `windows-sandbox-rs` crate and `core/src/windows_sandbox*.rs` stay removed. (commits `fb67fde605`, `b6883dda50`)
- [ ] `lmstudio` crate stays removed. (commit `46627d46a0`)
- [ ] ~~`chatgpt` crate stays removed.~~ **SPEC STALE:** the fork parent `1a74b0cc7f` KEEPS the `chatgpt` crate (full, as a workspace member) — this was never actually removed in the fork. Not a regression to re-remove; left here only to correct the record. (commit `b0959759a0` not in fork ancestry)
- [ ] TUI ChatGPT connector listing UI stays removed. (commit `3f2215deff`)
- [ ] `mcp-server` (Codex-as-MCP-server, inverse of codex-mcp) crate stays removed. (commit `c17284cbdc`)
- [ ] Feedback upload integration, TUI feedback view, and feedback/upload v2 RPC stay removed. A no-op `codex-feedback` compatibility crate remains in the workspace. (commits `4d5cce1b35`, `59084856f0`)
  - **Decision (user, 2026-06-21):** when a rebase reintroduces the full crate, the fix is to **remove the feedback call sites** (the points in core/tui/app-server that invoke feedback upload/diagnostics) and reduce the crate to inert no-ops. **Do NOT try to preserve upstream's feedback data model** — type fidelity does not matter. Strip callers + crate internals; stub only the minimal surface needed to compile. The goal is zero feedback egress, not API parity with upstream.
- [ ] ~~`otel` crate stays removed; stub types remain in `core/src/telemetry.rs`.~~ **SPEC STALE:** the fork parent `1a74b0cc7f` KEEPS the full `otel` crate as a workspace member (the `core/src/telemetry.rs` 3-line stub is also present, but `otel` itself was never removed in the fork). Not a regression to re-remove. (commit `5d0c63fd45` not in fork ancestry)
- [ ] `cloud-requirements` crate stays removed. (commit `f17766b20e`)
- [ ] `aws-auth` crate and Amazon Bedrock provider stay removed. (commit `e866b86470`)
- [ ] `analytics` crate stays gutted in-place to no-ops. (commit `f2e7ab2a46`)
  - **Decision (user, 2026-06-21):** when a rebase reintroduces the full pipeline (client/events/reducer), the fix is to **remove the analytics call sites** (where core/tui/app-server emit analytics events) and reduce the crate to inert no-ops. **Do NOT reproduce upstream's analytics data model** (`TurnProfile`, the `CodexErrKind` taxonomy, `GuardianReviewSessionAnalyticsParams`, etc.) — type fidelity does not matter. Strip callers + crate internals; stub only the minimal surface needed to compile. The goal is zero telemetry egress, not API parity with upstream.
- [ ] `rollout-trace` stays inlined into `codex-core` as a no-op; standalone crate removed from the workspace. (commits `af03000a8a`, `95e180c2ac`; re-applied post-merge `ee0c349dee`)
- [ ] `exec-server` remote/WebSocket backend stays removed. (commit `e212445f28`)

### Feature flags removed

- [ ] `RemoteModels` feature flag stays removed (Stage::Removed). (commit `cf84f8b07a`)
- [ ] `WebSearchRequest`, `WebSearchCached`, `SearchTool` feature flags stay removed (Stage::Removed). (commit `f5249a4570`)
- [ ] `UseLegacyLandlock` feature flag and the legacy Landlock code path stay removed. (commit `6a713150b7`)
- [ ] `LegacyMultiAgentV1` feature flag stays removed. (commit `583ed3144a`)
- [ ] `LegacyShellCompat` feature flag stays removed. (commit `b1c1c6e350`)
- [ ] `Sqlite`, `WindowsSandbox`, and `WindowsSandboxElevated` feature flags stay removed, along with their corresponding legacy config/schema keys. (commit `251ea266ff`)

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

- [ ] `default-members = ["cli"]` remains set in workspace `Cargo.toml` so `cargo build` only touches the shipped binary.
- [ ] `mold` linker, `target-cpu=native`, and `-Z share-generics=y` remain configured in `codex-rs/.cargo/config.toml`. `RUSTC_BOOTSTRAP=1` must remain set in the build environment.
- [ ] Dev profile keeps `debug = "line-tables-only"` and `split-debuginfo = "unpacked"`.
- [ ] `docs/gpt-5.4-underperformance-fix.md` remains present; it records the local model-instruction benchmark note added with the feature-flag cleanup commit.

(These are removal invariants; mark `[x]` only if a real test asserts the removal stays removed. Most stay `[ ]`.)

## How it works

- `docs/wiki/systems/upstream-removals.md` — stub, not yet written.
- `docs/osso_fork.md` — fork-divergence index entry.

## Implementation inventory

- `codex-rs/Cargo.toml` — workspace membership and default build target policy.
- `codex-rs/.cargo/config.toml` — local build and linker settings retained by the fork.
- `codex-rs/features/src/tests.rs` — feature/spec guard that catches duplicated or reintroduced feature variants.
- `docs/gpt-5.4-underperformance-fix.md` — retained local model-instruction benchmark note.
- `docs/osso_fork.md` — fork-divergence index for removed upstream subsystems.

## Tests asserting this spec

- `codex-rs/features/src/tests.rs` — `every_feature_has_exactly_one_spec`: catches reintroduced or duplicated `Feature` variants.

## Known gaps (current cycle)

- [ ] After each rebase, compare the fork-parent tree state for the removed paths against the current tree instead of trusting stale commit SHAs.
- [ ] If upstream introduced a new peripheral feature on top of a removed one, decide whether it falls under the same "fork does not ship this" criterion before adding a deletion commit.
- [ ] Re-run dependency cleanup after rebases to catch newly introduced unused crate-level dependencies.
- [ ] Verify more than compilation after each rebase: launch the binary and run `cargo test -p codex-features`.

## Out of scope

- None noted.
