# MultiAgentV2 (sub-agent collaboration tools)

The shipped multi-agent tool surface that lets a parent agent spawn,
message, list, wait on, and close child agents. Source lives in
`codex-rs/core/src/tools/handlers/multi_agents_v2/`,
`codex-rs/core/src/tools/handlers/multi_agents_common.rs`, and
`codex-rs/core/src/tools/handlers/multi_agents_spec.rs`. Gated behind
`Feature::MultiAgentV2` (Stage::Stable, default-enabled).

## What it must do

### Tool surface (six tools)

- [x] `spawn_agent` spawns a child with a `task_name`, optional fork mode, optional agent-type override, and returns the child's canonical agent path (`multi_agent_v2_spawn_requires_task_name`, `multi_agent_v2_spawn_partial_fork_turns_allows_agent_type_override`, `multi_agent_v2_spawn_returns_path_and_send_message_accepts_relative_path`).
- [x] `send_message` sends a message to an existing child or to root (`multi_agent_v2_spawn_returns_path_and_send_message_accepts_relative_path`, `multi_agent_v2_send_message_accepts_root_target_from_child`).
- [x] `followup_task` assigns a follow-up task and interrupts a busy child without losing the message (`multi_agent_v2_followup_task_interrupts_busy_child_without_losing_message`).
- [x] `wait_agent` accepts bounded timeout arguments and returns mailbox-activity or timeout summaries (`multi_agent_v2_wait_agent_accepts_timeout_only_argument`, `multi_agent_v2_wait_agent_accepts_explicit_timeout_at_configured_max`, `multi_agent_v2_wait_agent_returns_summary_for_mailbox_activity`).
- [x] `list_agents` enumerates live agents with status, reports last task message when available, and supports relative-path-prefix filtering (`multi_agent_v2_list_agents_returns_completed_status_without_encrypted_spawn_preview`, `multi_agent_v2_list_agents_filters_by_relative_path_prefix`).
- [x] `interrupt_agent` interrupts a child by task-name target and leaves the agent available afterward (`multi_agent_v2_interrupt_agent_accepts_task_name_target`).

### Spawn semantics

- [x] Requires a `task_name` (`multi_agent_v2_spawn_requires_task_name`).
- [x] `fork_turns` accepts `none`, `all`, or a positive integer string, and rejects invalid strings and zero (`multi_agent_v2_spawn_fork_turns_none_allows_agent_type_override`, `multi_agent_v2_spawn_defaults_to_full_fork_and_rejects_child_model_overrides`, `multi_agent_v2_spawn_rejects_zero_fork_turns`, `multi_agent_v2_spawn_rejects_invalid_fork_turns_string`).
- [x] Omitting `fork_turns` uses the full-fork validation path and rejects child model overrides (`multi_agent_v2_spawn_defaults_to_full_fork_and_rejects_child_model_overrides`).
- [x] `fork_turns:none` and partial-fork variants allow agent-type overrides (`multi_agent_v2_spawn_fork_turns_none_allows_agent_type_override`, `multi_agent_v2_spawn_partial_fork_turns_allows_agent_type_override`).
- [x] Rejects the legacy v1 `items` field and the legacy `fork_context` field (`multi_agent_v2_spawn_rejects_legacy_items_field`, `multi_agent_v2_spawn_rejects_legacy_fork_context`).
- [x] Returns the child's path; `send_message` accepts that path verbatim or as a relative form (`multi_agent_v2_spawn_returns_path_and_send_message_accepts_relative_path`).
- [x] Surfaces task-name validation errors back to the model (`multi_agent_v2_spawn_requires_task_name`).
- [x] Build config preserves turn-context values (`build_agent_spawn_config_uses_turn_context_values`) and base user
      instructions; resume builds clear base instructions (`build_agent_spawn_config_uses_turn_context_values`, `build_agent_resume_config_clears_base_instructions`).
- [x] `require_output=true` status projection marks completed agents as failed (`require_output_marks_generic_completion_as_failed`) in
      agent listing/status projection unless their final answer
      contains structured `PASS:` / `FAIL:` evidence (`require_output_accepts_structured_pass_fail_completion`).

### Message routing

- [x] `send_message` accepts a root target from a child (`multi_agent_v2_send_message_accepts_root_target_from_child`).
- [x] `send_message` rejects the legacy `items` field and an `interrupt` parameter (`multi_agent_v2_send_message_rejects_legacy_items_field`, `multi_agent_v2_send_message_rejects_interrupt_parameter`).
- [x] `followup_task` rejects a root target from a child (`multi_agent_v2_followup_task_rejects_root_target_from_child`).
- [x] `followup_task` interrupts a busy child without losing the message (`multi_agent_v2_followup_task_interrupts_busy_child_without_losing_message`).
- [x] `followup_task` completion notifies the parent on every turn (`multi_agent_v2_followup_task_completion_notifies_parent_on_every_turn`).
- [x] `followup_task` rejects the legacy `items` field (`multi_agent_v2_followup_task_rejects_legacy_items_field`).
- [x] An interrupted turn does NOT notify the parent (`multi_agent_v2_interrupted_turn_does_not_notify_parent`).

### List

- [x] Returns completed status and reports the last task message when one is available (`multi_agent_v2_list_agents_returns_completed_status_without_encrypted_spawn_preview`, `multi_agent_v2_list_agents_filters_by_relative_path_prefix`).
- [x] Filters by relative path prefix (`multi_agent_v2_list_agents_filters_by_relative_path_prefix`).
- [x] Omits closed agents (`multi_agent_v2_list_agents_omits_closed_agents`).

### Wait

- [x] Accepts a timeout-only argument (`multi_agent_v2_wait_agent_accepts_timeout_only_argument`).
- [x] Returns "no agents" without waiting when there are none (`multi_agent_v2_wait_agent_returns_no_agents_when_no_descendants`).
- [x] Returns a summary for mailbox activity (`multi_agent_v2_wait_agent_returns_summary_for_mailbox_activity`).
- [x] Returns immediately for mail already queued (`multi_agent_v2_wait_agent_returns_for_already_queued_mail`).
- [x] Wakes on any mailbox notification (`multi_agent_v2_wait_agent_wakes_on_any_mailbox_notification`).
- [x] Does NOT return completed content (live signal only) (`multi_agent_v2_wait_agent_does_not_return_completed_content`).

### Close

- [x] Accepts a task-name target (`multi_agent_v2_interrupt_agent_accepts_task_name_target`).
- [x] Rejects a root target and a raw `agent_id` (`multi_agent_v2_interrupt_agent_rejects_root_target_and_id`, `multi_agent_v2_interrupt_agent_rejects_non_root_raw_agent_id`).

## How it works

- `docs/wiki/systems/multi-agent-v2.md` (stub — not yet written).

## Implementation inventory

- `codex-rs/core/src/tools/handlers/multi_agents_spec.rs` — tool spec constructors:
  `create_spawn_agent_tool_v2`, `create_send_message_tool`,
  `create_followup_task_tool`, `create_wait_agent_tool_v2`,
  `create_list_agents_tool`, `create_interrupt_agent_tool_v2`.
- `codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs` — spawn handler, fork-mode validation, child-config build.
- `codex-rs/core/src/tools/handlers/multi_agents_v2/send_message.rs` — direct mailbox messages.
- `codex-rs/core/src/tools/handlers/multi_agents_v2/followup_task.rs` — interrupt-aware task delivery.
- `codex-rs/core/src/tools/handlers/multi_agents_v2/wait.rs` — mailbox wait + summary.
- `codex-rs/core/src/tools/handlers/multi_agents_v2/list_agents.rs` — agent enumeration + filter.
- `codex-rs/core/src/tools/handlers/multi_agents_v2/interrupt_agent.rs` — interrupt-by-task-name.
- `codex-rs/core/src/tools/handlers/multi_agents_v2/message_tool.rs` — shared message-tool plumbing.
- `codex-rs/core/src/tools/handlers/multi_agents_common.rs` — shared helpers (`build_agent_spawn_config`, `build_agent_resume_config`, `build_wait_agent_statuses`, `parse_collab_input`, error mapping).
- `codex-rs/core/src/agent/control.rs` — `AgentControl::list_agents`, `spawn_forked_thread`, mailbox routing.
- `codex-rs/tui/src/slash_command.rs` and `codex-rs/tui/src/chatwidget/slash_dispatch.rs` — `/agents` command registration and dispatch.
- `codex-rs/tui/src/app/session_lifecycle.rs` — `/agents` transcript rendering from the same agent-navigation cache as `/agent`.
- `codex-rs/core/src/thread_rollout_truncation.rs` — fork-turn boundary detection (`truncate_rollout_to_last_n_fork_turns`).

## Tests asserting this spec

- `codex-rs/core/src/tools/handlers/multi_agents_tests.rs` — 30+ inline tests prefixed `multi_agent_v2_*` covering every bullet above plus `build_agent_spawn_config_*` and `build_agent_resume_config_*` helpers.
- `codex-rs/core/tests/suite/spawn_agent_description.rs` — tool-description rendering.
- `codex-rs/core/tests/suite/subagent_notifications.rs` — parent-side notification semantics.
- `codex-rs/core/src/tools/handlers/subagent_communication_tests.rs` —
  multi-level nesting and delivery guarantees.
- `codex-rs/core/tests/suite/agents_md.rs` — child AGENTS.md inheritance.
- `codex-rs/core/tests/suite/agent_jobs.rs` — agent_jobs (`spawn_agents_on_csv`) integration with v2 spawn.
- `codex-rs/core/src/tools/handlers/multi_agents_v2/wait.rs` — `wait_agent` result status/count/warning behavior.
- `codex-rs/core/src/agent/control_tests.rs` — required-output status projection for listed agents.
- `codex-rs/git-utils/src/operations.rs` — non-interactive git editor environment guard used by rebase/commit-capable helper paths.
- `codex-rs/tui/src/chatwidget/tests/slash_commands.rs` — `/agents` dispatch.
- `codex-rs/tui/src/app/tests.rs` — `/agents` transcript rendering and non-final filter.

## Validated with

- `just test -p codex-core multi_agent_v2_wait_agent`
- `just test -p codex-core multi_agent_v2_followup_task`
- `just test -p codex-core status_filter_matches_expected_agent_statuses multi_agent_v2_list_agents`
- `just test -p codex-core warns_when_completed_agent_returns_no_evidence_for_evidence_task does_not_warn_when_completed_agent_returns_concrete_evidence does_not_warn_for_generic_answer_when_task_did_not_request_evidence`
- `just test -p codex-core require_output_marks_generic_completion_as_failed require_output_accepts_structured_pass_fail_completion require_output_leaves_unrequired_completion_unchanged`
- `just test -p codex-core multi_agent_v2_spawn_history_scope_none_allows_agent_type_override multi_agent_v2_spawn_history_scope_none_frames_task_apart_from_bootstrap_context multi_agent_v2_spawn_fork_turns_none_allows_agent_type_override multi_agent_v2_spawn_rejects_both_history_scope_and_fork_turns multi_agent_v2_spawn_rejects_invalid_fork_turns_string multi_agent_v2_spawn_rejects_zero_fork_turns multi_agent_v2_spawn_fork_turns_all_rejects_agent_type_override`
- `just test -p codex-git-utils git_commands_disable_interactive_editors`
- `just test -p codex-tui agents_slash_command_requests_agent_list_output show_agents_list_renders_picker_cache_and_non_final_filter`

## Known gaps (current cycle)

No open gaps. Current-cycle backlog items have been promoted into the
permanent contract above and are covered by the tests listed in `Validated with`.

## Out of scope

- Reviving the deprecated v1 multi-agent tool surface. v1 was
  removed in commit `583ed3144a`. Any compat work targets v2's
  protocol, not a re-introduction of v1 names.
- Rebase-risk tracking. During merge planning, verify v2 spawn,
  `send_message`, `wait_agent`, and `list_agents` tests after registry changes,
  and regenerate schemas if `protocol/v2.rs` changes.
