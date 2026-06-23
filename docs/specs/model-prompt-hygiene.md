# Model Prompt Hygiene

This spec covers two small but merge-sensitive fork-local changes that keep model metadata and generated artifacts aligned with Osso workflow expectations. First, the `apply_patch` instruction for GPT-5.4 in `codex-rs/models-manager/models.json` is shortened and relaxed so the model is encouraged to use the patch tool without over-constraining every edit path. Second, `.gitignore` is extended to ignore `*.snap.new` files so transient `insta` snapshot output does not contaminate fork commits. A related benchmark note is preserved in `docs/gpt-5.4-underperformance-fix.md`. See docs/osso_fork.md for the fork-divergence index; how it works belongs in docs/wiki/systems/model-prompt-hygiene.md.

## What it must do

### GPT-5.4 apply_patch wording
- [x] The GPT-5.4 model entry in `codex-rs/models-manager/models.json` contains the relaxed `apply_patch` instruction asserted by the prompt-hygiene test (`bundled_gpt54_keeps_relaxed_apply_patch_instruction` in `codex-rs/models-manager/src/manager_tests.rs`).
- [x] The instruction does not contain the forbidden over-constraining apply-patch phrases enumerated by `bundled_gpt54_keeps_relaxed_apply_patch_instruction` in `codex-rs/models-manager/src/manager_tests.rs`.

### Snapshot ignore
- [x] `.gitignore` includes a rule ignoring `*.snap.new` files (`repo_gitignore_excludes_pending_insta_snapshots` in `codex-rs/models-manager/src/manager_tests.rs`).

## How it works

- `docs/wiki/systems/model-prompt-hygiene.md` (stub — not yet written).
- `docs/osso_fork.md` — fork-divergence index entry.
- `docs/gpt-5.4-underperformance-fix.md` — local model-instruction benchmark note; link here when the wiki stub is written.

## Implementation inventory

- `codex-rs/models-manager/models.json` — contains the GPT-5.4 model entry with the relaxed `apply_patch` instruction.
- `.gitignore` — extended with `*.snap.new` to suppress transient insta output.
- `docs/gpt-5.4-underperformance-fix.md` — records the benchmark rationale for the instruction change.

## Tests asserting this spec

- `codex-rs/models-manager/src/manager_tests.rs` — `bundled_gpt54_keeps_relaxed_apply_patch_instruction`, `repo_gitignore_excludes_pending_insta_snapshots`

## Validated with

- `just test -p codex-models-manager bundled_gpt54_keeps_relaxed_apply_patch_instruction repo_gitignore_excludes_pending_insta_snapshots`

## Known gaps (current cycle)

Low to medium. Upstream frequently regenerates `codex-rs/models-manager/models.json`, so inspect the GPT-5.4 model entry by hand after each merge instead of assuming a JSON merge preserved the intended prompt text.

## Out of scope

- None noted.
