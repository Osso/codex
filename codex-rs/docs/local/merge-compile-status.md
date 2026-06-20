# Merge compile-fix status

Branch: merge-upstream-main  |  Worktree: ~/Repos/codex-merge  |  HEAD: 4b854ccd95

## Done
- All 253 merge conflicts resolved; proper 2-parent merge (fork 1a74b0cc7f + upstream fc8c6b7384).
- Workspace manifests fully reconciled; Cargo.lock regenerated; 644 dependency crates build.
- ~15 workspace crates compile: features, sandboxing, exec-server (adopt upstream), otel,
  model-provider (Bedrock dropped), hooks (ported), analytics (fork), feedback (fork),
  core-skills, rollout, prompts, thread-store, core-plugins, tool-api (fork).

## Key learnings / recipes
- The merge DROPPED many fork-only files. When cargo says "file not found for module X" or
  "could not find X in crate root", restore from fork: git checkout 1a74b0cc7f -- <path>.
- Collision crates (both fork+upstream diverged) — take ONE side wholesale then port:
  exec-server=upstream; hooks/analytics/feedback/tool-api=fork.
- AskForApproval: keep BOTH Never + AutoApprove; every match needs an AutoApprove arm
  (group with Never). use_legacy_landlock: fork removed it — strip remaining refs.
- rollout_trace is a core MODULE (crate::rollout_trace), not a crate.
- PathUri migration: AbsolutePathBuf -> PathUri. PathUri has from_abs_path, Display, to_path_buf.
- otel MetricsClient is a stub: add missing methods/consts as needed.

## Remaining (deep API porting, multi-day) — order: core -> tui -> app-server
- codex-core: ~95 errors. Restore dropped fork core files (crate::windows_sandbox is an UPSTREAM
  module not merged — bring it or drop upstream refs); add missing dep types
  (codex_analytics::TurnCodexErrorFact / GuardianReviewSessionAnalyticsParams,
  codex_otel::GUARDIAN_*_METRIC consts, codex_hooks::Start/StopHookTarget,
  codex_config::CloudRequirementsLoader); fix E0425/E0433/E0422; Op::UserInput fields; PathUri.
- codex-tui: not yet reached (depends on core).
- codex-app-server: not yet reached.

## Resume loop
cargo check -p codex-core --message-format=short 2>&1 | tee /tmp/claude/cargo.out
# fix top errors, repeat; then tui, then app-server; then:
cargo check --workspace ; cargo insta accept ; cargo test
