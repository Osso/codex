# Subagent / inter-agent communication

This spec covers v2 multi-agent UX polish: how the TUI surfaces agent-to-agent
traffic as readable cells, how session plumbing drives reliable delivery and
early-exit semantics, and how the keyboard lets users navigate and close agent
threads without leaving the primary flow. The primary source lives in
`codex-rs/tui/src/inter_agent_message.rs` (pretty-print rendering) and the
`multi_agents_v2` handlers under
`codex-rs/core/src/tools/handlers/multi_agents_v2/` (wait, spawn, message
tool). See `docs/osso_fork.md` for the fork-divergence index; how it works
belongs in `docs/wiki/systems/subagent-communication.md`.

## What it must do

### Rendering

- [x] `InterAgentCommunication` JSON blobs are parsed and formatted as a compact `author → recipient` cell instead of raw JSON (`pretty_prints_plain_inter_agent_message`, `pretty_prints_subagent_notification` in `inter_agent_message.rs`).
- [x] JSON that is not an `InterAgentCommunication` produces no rendered cell — `pretty_inter_agent_message` returns `None` (`returns_none_for_non_communication_json`).

### Turn plumbing

- [x] Trigger-turn subagent notifications are tracked by the input queue so that truncation logic counts those messages as turn boundaries (`input_queue_tracks_pending_trigger_turn_mail`, `thread_idle_lifecycle_waits_for_trigger_turn_mailbox_work`, and `trigger_turn_mailbox_mail_waits_for_next_turn_after_answer_boundary` in `codex-rs/core/src/session/tests.rs`; `truncates_rollout_to_last_n_fork_turns_counts_trigger_turn_messages` in `codex-rs/core/src/thread_rollout_truncation_tests.rs`).

### wait_agent semantics

- [x] `wait_agent` returns immediately with a "No live agents to wait for." result when no descendant agents exist, rather than blocking until timeout (`multi_agent_v2_wait_agent_returns_no_agents_when_no_descendants` in `codex-rs/core/src/tools/handlers/multi_agents_tests.rs`).
- [x] `wait_agent` emits wait begin events containing nested descendant thread IDs and wait end events containing nested descendant statuses (`multi_agent_v2_wait_agent_reports_nested_descendant_statuses` in `codex-rs/core/src/tools/handlers/subagent_communication_tests.rs`).

### Spawn delivery

- [x] Spawned agents receive their initial task exactly once as a trigger-turn `InterAgentCommunication` operation (`multi_agent_v2_spawn_agent_delivers_initial_task_exactly_once` in `codex-rs/core/src/tools/handlers/subagent_communication_tests.rs`).

### Agent navigation

- [x] Agent navigation slot mapping reserves slot 1 for the main thread (`slot_thread_id_maps_slot_one_to_primary_thread`); slots 2–9 map to live agents in spawn order, consistent with `AgentNavigationState` ordering (`slot_thread_id_maps_later_slots_to_agents_in_spawn_order` in `agent_navigation.rs`).
- [x] Removed agent threads are pruned from direct slot shortcuts (`remove_drops_thread_from_direct_slots` in `agent_navigation.rs`).

### Agent-local close

- [x] The platform shortcut matcher treats Ctrl+D as the close-agent shortcut (`close_agent_shortcut_matches_ctrl_d` in `platform_actions.rs`).

## How it works

- `docs/wiki/systems/subagent-communication.md` (stub — not yet written).
- `docs/specs/multi-agent-v2.md` — the underlying v2 tool-surface contract
  this polishes.
- `docs/osso_fork.md` — fork-divergence index entry.

## Implementation inventory

- `codex-rs/tui/src/inter_agent_message.rs` — self-contained parsing and
  pretty-printing of `InterAgentCommunication` and subagent-notification JSON.
- `codex-rs/tui/src/chatwidget.rs` — integration point: detects inter-agent
  blobs in assistant turns and routes them through the renderer.
- `codex-rs/tui/src/app/agent_navigation.rs` — `AgentNavigationState`: ordered
  thread registry, slot mapping, adjacent-thread cycling, and pruning of closed
  threads.
- `codex-rs/tui/src/app/input.rs` — key-event dispatch for Alt+1–9 agent
  navigation and Ctrl+D close-agent shortcut.
- `codex-rs/tui/src/app/platform_actions.rs` — `close_agent_shortcut_matches`
  predicate and `maybe_close_active_agent_thread` action.
- `codex-rs/tui/src/app/session_lifecycle.rs` — thread startup/teardown hooks
  that update `AgentNavigationState`.
- `codex-rs/tui/src/app/side.rs` — side-pane rendering that reflects current
  agent nav state.
- `codex-rs/core/src/tools/handlers/multi_agents_v2/wait.rs` — `wait_agent`
  handler: early-return on empty descendants, descendant-prefix filtering,
  timeout loop, and reap-on-exit.
- `codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs` — `spawn_agent`
  handler: task delivery, fork-mode resolution, model/reasoning inheritance.
- `codex-rs/core/src/tools/handlers/multi_agents_v2/message_tool.rs` — `send_message` / `followup_task` routing between threads.
- `codex-rs/core/src/session/turn.rs` — turn-boundary and trigger-turn
  propagation consumed by compaction.
- `codex-rs/core/src/state/session.rs` — session-level thread registry and
  agent-status lookups used by wait and navigation.

## Tests asserting this spec

- `codex-rs/tui/src/inter_agent_message.rs` (inline tests):
  `pretty_prints_subagent_notification`,
  `pretty_prints_plain_inter_agent_message`,
  `returns_none_for_non_communication_json`
  — run via `cargo test -p codex-tui inter_agent_message`.
- `codex-rs/tui/src/app/agent_navigation.rs` (inline tests):
  `remove_drops_thread_from_direct_slots`,
  `slot_thread_id_maps_slot_one_to_primary_thread`,
  `slot_thread_id_maps_later_slots_to_agents_in_spawn_order`,
  `adjacent_thread_id_wraps_in_spawn_order`
  — run via `cargo test -p codex-tui`.
- `codex-rs/tui/src/app/platform_actions.rs` (inline test):
  `close_agent_shortcut_matches_ctrl_d`
  — run via `cargo test -p codex-tui`.
- `codex-rs/core/src/tools/handlers/multi_agents_tests.rs`:
  `multi_agent_v2_wait_agent_accepts_timeout_only_argument`,
  `multi_agent_v2_wait_agent_returns_no_agents_when_no_descendants`,
  `multi_agent_v2_wait_agent_returns_summary_for_mailbox_activity`,
  `multi_agent_v2_list_agents_omits_closed_agents`
  — run via `just test -p codex-core ...`.
- `codex-rs/core/src/tools/handlers/subagent_communication_tests.rs`:
  `multi_agent_v2_wait_agent_reports_nested_descendant_statuses`,
  `multi_agent_v2_spawn_agent_delivers_initial_task_exactly_once`
  — run via `just test -p codex-core ...`.
- `codex-rs/core/src/session/input_queue.rs` and
  `codex-rs/core/src/session/tests.rs`:
  `input_queue_tracks_pending_trigger_turn_mail`,
  `thread_idle_lifecycle_waits_for_trigger_turn_mailbox_work`,
  `trigger_turn_mailbox_mail_waits_for_next_turn_after_answer_boundary`
  — run via `just test -p codex-core ...`.
- Snapshot: `collab_agent_transcript.snap` — accepted snapshot coverage for the
  rendered transcript cell.

## Validated with

- `just test -p codex-tui inter_agent_message slot_thread_id_maps_slot_one_to_primary_thread slot_thread_id_maps_later_slots_to_agents_in_spawn_order adjacent_thread_id_wraps_in_spawn_order remove_drops_thread_from_direct_slots close_agent_shortcut_matches_ctrl_d`
- `just test -p codex-core multi_agent_v2_wait_agent_accepts_timeout_only_argument multi_agent_v2_wait_agent_returns_no_agents_when_no_descendants multi_agent_v2_wait_agent_reports_nested_descendant_statuses multi_agent_v2_spawn_agent_delivers_initial_task_exactly_once multi_agent_v2_wait_agent_returns_summary_for_mailbox_activity multi_agent_v2_list_agents_omits_closed_agents`
- `just test -p codex-core input_queue_tracks_pending_trigger_turn_mail thread_idle_lifecycle_waits_for_trigger_turn_mailbox_work trigger_turn_mailbox_mail_waits_for_next_turn_after_answer_boundary`

## Known gaps (current cycle)

Medium. The `inter_agent_message.rs` module is self-contained and should
survive upstream merges without conflict. `chatwidget.rs` and the
`wait`/`message` handlers overlap with ongoing upstream multi-agent work and
are the most likely collision points. Resolve by rebasing the inter-agent
rendering hook in `chatwidget.rs` against upstream's version of the same
assistant-message dispatch loop, and re-verify the `wait_agent` early-return
path if upstream changes descendant-enumeration logic.

## Out of scope

- None noted.
