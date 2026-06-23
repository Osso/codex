# Resume Picker SQLite-First Listing

The resume picker SQLite-first listing keeps `codex resume` startup latency proportional to a SQLite row query instead of parsing JSONL rollout heads for every displayed row. Because a thread's first user message and preview are immutable once captured, the picker trusts state DB metadata for initial row rendering and reserves JSONL reads for fallback, repair, transcript preview, and full session resume of the selected thread. The feature lives in `codex-rs/thread-store/src/local/list_threads.rs`, `codex-rs/rollout/src/state_db.rs`, `codex-rs/rollout/src/recorder.rs`, and `codex-rs/tui/src/resume_picker.rs`. See docs/osso_fork.md for the fork-divergence index; how it works belongs in docs/wiki/systems/resume-picker-sqlite.md.

## What it must do

### SQLite-first listing

- [x] Normal local thread listing returns SQLite-backed rows even when the caller did not set `use_state_db_only` (`list_threads_uses_sqlite_preview_without_rollout_head_scan`).
- [x] If SQLite returns a cursor page or the caller explicitly requested state-DB-only behavior, the thread-store returns that SQLite page (`list_threads_returns_sqlite_cursor_page_without_rollout_scan`, `list_threads_state_db_only_returns_empty_sqlite_page_without_rollout_scan`).
- [x] If SQLite cannot answer or returns an empty first page, the existing rollout scan/repair path is used as a fallback, keeping older or incomplete stores functional (`list_threads_falls_back_to_rollout_scan_when_sqlite_empty_first_page`).
- [x] SQLite-supplied preview text is used for listed thread rows (`list_threads_uses_sqlite_preview_without_rollout_head_scan`).

### Thread-store listing latency

- [x] `LocalThreadStore::list_threads` returns DB-backed rows when state DB metadata exists (`list_threads_uses_sqlite_preview_without_rollout_head_scan`, `list_threads_returns_sqlite_cursor_page_without_rollout_scan`).

### Correctness constraints

- [x] SQLite title search results are preserved in state-DB-only title-search listing (`list_threads_preserves_sqlite_title_search_results`).
- [x] Active/archived collection selection is respected when the state DB answers the query (`list_threads_selects_active_or_archived_collection_from_sqlite`).
- [x] Resume-picker lookup parameters preserve local filters when using state-DB-only lookup mode for embedded sessions (`latest_session_lookup_params_keep_local_filters_for_embedded_sessions`).

## How it works

- `docs/wiki/systems/resume-picker-sqlite.md` (stub — not yet written).
- `docs/osso_fork.md` — fork-divergence index entry (§19).

## Implementation inventory

- `codex-rs/thread-store/src/local/list_threads.rs` — `list_threads` entry point; `list_state_db_threads` fast path; `should_return_state_db_page` predicate; `list_rollout_threads` retained as fallback.
- `codex-rs/rollout/src/state_db.rs` — SQLite metadata store; provides thread rows for picker without JSONL access.
- `codex-rs/rollout/src/recorder.rs` — writes immutable first-message and preview metadata into the state DB at record time.
- `codex-rs/tui/src/resume_picker.rs` — picker UI; renders rows from thread-store; scroll/footer/progress helpers.

## Tests asserting this spec

- `codex-rs/thread-store/src/local/list_threads.rs` — `list_threads_uses_sqlite_preview_without_rollout_head_scan`, `list_threads_preserves_sqlite_title_search_results`, `list_threads_selects_active_or_archived_collection`, `list_threads_uses_default_provider_when_rollout_omits_provider`, `list_threads_returns_local_rollout_summary`, `list_threads_rejects_invalid_cursor`
- `codex-rs/thread-store/src/local/list_threads_sqlite_tests.rs` — `list_threads_returns_sqlite_cursor_page_without_rollout_scan`, `list_threads_state_db_only_returns_empty_sqlite_page_without_rollout_scan`, `list_threads_falls_back_to_rollout_scan_when_sqlite_empty_first_page`, `list_threads_selects_active_or_archived_collection_from_sqlite`
- `codex-rs/tui/src/lib.rs` — `latest_session_lookup_params_keep_local_filters_for_embedded_sessions`

## Validated with

- `just test -p codex-thread-store local::list_threads`
- `just test -p codex-tui latest_session_lookup_params_keep_local_filters_for_embedded_sessions`

## Known gaps (current cycle)

Medium. Upstream may keep the rollout recorder filesystem-first repair policy. Preserve the thread-store boundary behavior: picker/list callers must get DB-backed rows first, and rollout head parsing must be a fallback or lazy visible-row operation — not the initial rendering path.

## Out of scope

- `codex resume --last` targeted lookup behavior.
- Full selected-session resume behavior (this covers picker/list discovery latency only).
- Remote thread listing or provider-side pagination changes.
