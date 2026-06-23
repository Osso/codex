# Hostrun

Hostrun is intended to be a stateful JavaScript host-execution runtime with a
standalone crate plus a Codex adapter. The current local setup has the
standalone checkout at `/home/osso/Repos/hostrun` and the Codex-side adapter in
`codex-rs/hostrun-adapter`, which is now a workspace member with passing focused
tests. Standalone MCP/approval behavior is covered by the Hostrun-side tests
listed below. How the runtime is wired internally belongs in
`docs/wiki/systems/hostrun.md`.

## What it must do

Extraction boundary:

- [x] Keep Hostrun's core execution context independent from Codex tool APIs (`standalone_manifest_has_no_codex_dependencies`) so
  the QuickJS runtime can move to a standalone Hostrun repository
  (`standalone_manifest_has_no_codex_dependencies`,
  `adapter_uses_standalone_hostrun_checkout_dependency`).
- [x] Keep `hostrun_eval` argument parsing and session dispatch in Hostrun-local code (`shared_eval_parser_and_runner_handle_hostrun_eval`).
- [x] Default the standalone stdio MCP server to AutoApprove (`stdio_mcp_server_defaults_to_auto_approve_host_operations`) for host operations
  because stdio MCP cannot deliver follow-up approval decisions back to Hostrun.
- [x] Move Codex extension/tool integration into `codex-hostrun-adapter` (`adapter_uses_standalone_hostrun_checkout_dependency`, `standalone_manifest_has_no_codex_dependencies`), leaving
  Hostrun free of `codex-extension-api` and `codex-tool-api` dependencies.
- [x] Keep standalone package metadata in `/home/osso/Repos/hostrun/Cargo.toml` and the stdio MCP lift-out/setup checklist in
  `/home/osso/Repos/hostrun/README.md`
  (`standalone_readme_documents_package_metadata_and_lift_out_checklist`).
- [x] Provide `hostrun-mcp` as the standalone stdio MCP binary name (`standalone_manifest_declares_mcp_binary_and_compatibility_alias`), while
  keeping `codex-hostrun-mcp` as a compatibility alias.
- [x] Add standalone package metadata to `/home/osso/Repos/hostrun/Cargo.toml` and a lift-out checklist to
  `/home/osso/Repos/hostrun/README.md`
  (`standalone_readme_documents_package_metadata_and_lift_out_checklist`).
- [x] Create a local standalone Hostrun package proof (`standalone_manifest_uses_registry_dependency_versions`) at
  `/home/osso/Repos/hostrun` with normal dependency versions, package name
  `hostrun`, and `hostrun-mcp`
  (`standalone_manifest_uses_registry_dependency_versions`,
  `standalone_readme_documents_package_metadata_and_lift_out_checklist`,
  `standalone_manifest_declares_mcp_binary_and_compatibility_alias`).
- [x] Point Codex's `codex-hostrun-adapter` at the standalone Hostrun package (`adapter_uses_standalone_hostrun_checkout_dependency`)
  through the workspace `hostrun` dependency, using the local
  `/home/osso/Repos/hostrun` checkout during this merge.
- [x] Keep Codex's Hostrun adapter in Codex so `hostrun_eval` continues to use the native output sink (`executor_forwards_hostrun_output_to_codex_native_output_sink`).
- [x] Ship a separate stdio MCP server (`standalone_manifest_declares_mcp_binary_and_compatibility_alias`) for Claude and other MCP clients, with
  host-specific progress and approval behavior documented as different from the
  Codex native adapter
  (`standalone_manifest_declares_mcp_binary_and_compatibility_alias`,
  `standalone_readme_documents_package_metadata_and_lift_out_checklist`).

### Feature gating and prompt contribution

- [x] Hide `hostrun_eval` when the Hostrun feature-gate path is disabled in tool-contributor tests (`feature_gated_install_hides_hostrun_when_disabled`).
- [x] The Hostrun feature-gated installer registers a thread-lifecycle contributor so feature state is captured per thread (`feature_gated_install_contributes_tool_and_instructions_when_enabled`).
- [x] The Hostrun feature-gated installer registers a prompt contributor when enabled (`feature_gated_install_contributes_tool_and_instructions_when_enabled`).
- [x] The Hostrun feature-gated installer contributes Hostrun library instructions only when enabled in tool-contributor tests (`feature_gated_install_hides_hostrun_when_disabled`, `feature_gated_install_contributes_tool_and_instructions_when_enabled`).
- [x] Keep the `hostrun_eval` tool schema minimal: the public input is `code` (`hostrun_eval_tool_spec_accepts_session_id_and_code` in `codex-rs/hostrun-adapter/src/tool_bundle.rs`).
- [x] Keep detailed Hostrun helper snippets out of the personal Hostrun preference rule file; the rule describes when to prefer Hostrun, while contributed instructions describe the Hostrun library surface (`personal_rules_keep_hostrun_api_surface_out_of_rule_files`).

### Persistent JavaScript session

- [x] Evaluate JavaScript in a persistent QuickJS session (`executor_returns_quickjs_eval_json`, `executor_reuses_one_quickjs_session_across_calls`).
- [x] Keep `globalThis.ctx` live across evaluations in the same session (`keeps_live_ctx_objects_across_evaluations`, `executor_reuses_one_quickjs_session_across_calls`).
- [x] Contributed instructions explicitly tell the model that `ctx` survives across later `hostrun_eval` calls and later assistant turns in the same Codex thread (`feature_gated_install_contributes_tool_and_instructions_when_enabled`).
- [x] Keep separate `ctx` state per session id (`store_keeps_sessions_separate_and_persistent`).
- [x] Preserve `ctx` after normal JavaScript exceptions (`keeps_ctx_alive_after_normal_exception`).
- [x] Return the executed code in the result for transcript visibility (`captures_console_messages_and_echoes_executed_code`).
- [x] Capture `console.log`, `console.info`, `console.warn`, `console.error`, and `console.debug` in the result (`captures_console_messages_and_echoes_executed_code`, `captures_all_console_levels`).
- [x] Provide `Array.prototype.containing(needle)` for substring filtering (`keeps_live_ctx_objects_across_evaluations`, `array_helpers_filter_and_transform_strings_without_mutating`).
- [x] Expose `host.cwd()` and `host.cd(path)` for persistent per-session cwd state (`host_cd_updates_session_cwd_for_relative_fs_and_cli_calls`).
- [x] Resolve relative Hostrun file paths, command working directories, command stdin files, output redirects, `rg.*`, and `fd.*` helpers against the session cwd (`host_cd_updates_session_cwd_for_relative_fs_and_cli_calls`, `host_cd_applies_to_relative_stdio_redirects_rg_and_fd_helpers`, `command_builder_in_sets_command_cwd`, `command_builder_in_works_with_run`).

### Approval-gated host library

- [x] Expose `tools.fs.write({ path, content })` as an approval-gated host file-write request (`returns_built_in_fs_write_approval`).
- [x] Expose public `rclone.deletefile(target)` as an approval-gated rclone delete request (`public_rclone_deletefile_returns_approval`).
- [x] Expose `cli.<program>(...args)` as an approval-gated host command request (`cli_program_proxy_preserves_arguments`, `cli_command_builder_run_returns_command_approval`).
- [x] Preserve `cli.<program>` arguments as argv-style data rather than shell text (`cli_program_proxy_preserves_arguments`).
- [x] Include the command program and arguments in the approval request for `cli.<program>` (`cli_program_proxy_preserves_arguments`).
- [x] Expose `which(program)` as a lazy command-builder helper for common PATH checks (`which_helper_returns_lazy_command_builder`).
- [x] Prefer public `fs.write` and `rclone.deletefile` in contributed instructions instead of their `tools.*` bridge forms (`feature_gated_install_contributes_tool_and_instructions_when_enabled`).
- [x] Expose `tools.github.createPR(options)` as a safe GitHub PR helper that runs `gh pr create` with Markdown body content passed via `--body-file -` stdin instead of shell-escaped `--body` strings (`github_create_pr_uses_body_file_stdin`).
- [x] Reject literal escaped newline sequences in `tools.github.createPR({ body })` by default so PR bodies do not publish visible `\n` text when the caller meant Markdown line breaks (`github_create_pr_rejects_literal_escaped_newlines`).
- [x] Expose `tools.git.commit(options)` as a safe Git commit helper that runs `git commit --file -` with commit message content passed through stdin instead of shell heredocs or command substitution (`git_commit_uses_file_stdin_for_message`).
- [x] Reject literal escaped newline sequences in `tools.git.commit({ body })` by default so commit messages do not contain visible `\n` text when the caller meant real line breaks (`git_commit_rejects_literal_escaped_newlines`).
- [x] Expose `fs.write(path, content)`, `fs.read(path)`, `fs.exists(path)`, and `fs.remove(path)` as approval-gated file helpers (`public_fs_write_returns_approval`, `public_fs_read_returns_approval`, `public_fs_exists_returns_approval`, `public_fs_remove_returns_approval`).
- [x] `hostrun_eval` executes approved `fs.write`, `fs.read`, `fs.exists`, and `fs.remove` operations after the tool invocation has passed its pre-tool approval layer (`approved_fs_helpers_write_read_exist_and_remove_files`).
- [x] Expose `fs.write(path, content)` as an approval-gated file-write helper (`public_fs_write_returns_approval`).
- [x] Expose `fs.glob(pattern, options)` as an approval-gated filesystem glob helper with optional file/directory filtering (`public_fs_glob_returns_approval`, `approved_fs_glob_lists_matching_paths_and_open_parses_by_extension`).
- [x] Expose `fs.open(path, options)` as a readable `fs.read` wrapper that parses JSON, JSONL, YAML, CSV, and TSV by extension (`approved_fs_glob_lists_matching_paths_and_open_parses_by_extension`).
- [x] Expose `fs.writeJson(path, value)`, `fs.writeYaml(path, value)`, and `fs.writeCsv(path, rows)` for structured file writes (`approved_structured_file_writes_execute_serialized_content`, `fs_write_json_serializes_pretty_json_before_approval`, `fs_write_yaml_serializes_nested_values_before_approval`, `fs_write_csv_quotes_cells_before_approval`).
- [x] Expose `tmp.file(prefix)` with automatic cleanup, and `tmp.dir(prefix)` with approval-gated explicit `.cleanup()` support (`approved_session_removes_tracked_temp_files_on_drop`, `approved_session_removes_tracked_temp_files_after_eval_error`, `tmp_dir_handle_has_path_and_cleanup_approval`).
- [x] Expose `tmp.file(prefix, options)` and `tmp.dir(prefix)` handles with deterministic `/tmp/hostrun-*` paths and approval-gated explicit `.cleanup()` (`tmp_file_handle_has_deterministic_path_and_write_approval`, `tmp_dir_handle_has_path_and_cleanup_approval`).
- [x] `tmp.file` handles support approval-gated `.write`, `.writeJson`, `.writeYaml`, and `.writeCsv` (`tmp_file_handle_has_deterministic_path_and_write_approval`, `tmp_file_structured_writes_and_cleanup_use_file_path`).
- [x] Approved Hostrun sessions track temp handles and remove existing temp files when the session is dropped, including after JavaScript evaluation errors (`approved_session_removes_tracked_temp_files_on_drop`, `approved_session_removes_tracked_temp_files_after_eval_error`).
- [x] Expose `rclone.deletefile(target)` and `rclone.lsf(target, options)` as readable wrappers for common rclone workflows (`public_rclone_deletefile_returns_approval`, `rclone_lsf_wrapper_builds_rclone_command`).
- [x] Expose `rclone.deletefile(target)` as an approval-gated rclone delete helper (`public_rclone_deletefile_returns_approval`).
- [x] Expose `rclone.lsf(target, options)` as a lazy command-builder wrapper (`rclone_lsf_wrapper_builds_rclone_command`).
- [x] Expose `fd.find`, `fd.files`, and `fd.dirs` as lazy command-builder wrappers (`fd_files_wrapper_builds_fdfind_command`).
- [x] Expose `rg.search`, `rg.files`, and `rg.matches` as readable wrappers around ripgrep, including structured match parsing where possible (`rg_search_wrapper_builds_rg_command`, `approved_rg_files_returns_matching_paths`, `approved_rg_matches_returns_structured_match_objects`).
- [x] Expose `rg.search(...)` as a lazy command-builder wrapper (`rg_search_wrapper_builds_rg_command`).
- [x] `rg.files(...)` returns matching path strings after approved execution, and `rg.matches(...)` parses `rg --json` output into structured match objects (`approved_rg_files_returns_matching_paths`, `approved_rg_matches_returns_structured_match_objects`).
- [x] Execute approved `cli.<program>` requests on the host and return exit status plus stdout/stderr handles or captured text (`approved_cli_command_explicitly_captures_stdout_stderr_and_exit_status`).

### HTTP client

- [x] Expose HTTP request builders for common API workflows without curl flags (`http_get_json_request_includes_redacted_metadata`, `approved_http_method_wrappers_execute_common_verbs`).
- [x] Expose method wrappers: `http.get`, `http.post`, `http.put`, `http.patch`, `http.delete`, and `http.head` (`approved_http_method_wrappers_execute_common_verbs`).
- [x] Preserve request headers in approval metadata, e.g. `{ headers: { Accept: "application/json" } }` (`http_get_json_request_includes_redacted_metadata`).
- [x] Preserve query params in approval metadata, e.g. `{ query: { q: "hostrun", limit: 20 } }` (`http_get_json_request_includes_redacted_metadata`).
- [x] Validate exactly one body source per request: `json`, `form`, `body`, `file`, or `multipart` (`http_rejects_ambiguous_body_sources`).
- [x] `json: value` sends `JSON.stringify(value)` and sets default JSON content/accept headers (`approved_http_post_sends_json_body_and_saves_response`).
- [x] `form: object` sends `application/x-www-form-urlencoded` (`approved_http_post_sends_form_body`).
- [x] `body: string` sends the raw request body in the runtime HTTP path (`approved_http_post_sends_raw_and_file_bodies`).
- [x] `file: path` sends file bytes as the whole request body (`approved_http_post_sends_raw_and_file_bodies`).
- [x] Preserve `multipart: object` fields and file-part metadata in approval metadata (`http_multipart_file_metadata_is_preserved`, `approved_http_post_sends_multipart_fields_and_files`).
- [x] Redact bearer/basic/API-key auth secrets from approval metadata (`http_get_json_request_includes_redacted_metadata`, `http_post_json_body_can_save_response_to_file`).
- [x] Support explicit timeout, retry policy, and redirect policy options (`http_policy_options_are_preserved_in_approval_metadata`, `approved_http_get_retries_after_timeout`, `approved_http_request_can_disable_redirects`).
- [x] Preserve TLS options in HTTP approval metadata (`http_policy_options_are_preserved_in_approval_metadata`).
- [x] Exercise TLS options in a runtime test (`approved_http_get_can_accept_invalid_tls_certificates`).
- [x] `throwOnError: true` turns non-2xx HTTP responses into JavaScript evaluation errors (`approved_http_request_can_throw_on_non_success_status`).
- [x] Expose response intent helpers `.text()`, `.json()`, `.bytes()`, and `.save(path)` in approval metadata (`http_multipart_file_metadata_is_preserved`, `http_get_json_request_includes_redacted_metadata`, `http_post_json_body_can_save_response_to_file`, `http_bytes_response_intent_is_preserved_in_approval_metadata`).
- [x] `hostrun_eval` executes approved HTTP requests for common methods with query parameters, headers, redacted auth metadata, JSON/form/raw/file bodies, and response text/json/bytes/save handling (`approved_http_get_executes_query_headers_and_json_response`, `http_get_json_request_includes_redacted_metadata`, `approved_http_post_sends_json_body_and_saves_response`, `approved_http_post_sends_form_body`, `approved_http_post_sends_raw_and_file_bodies`, `approved_http_post_sends_multipart_fields_and_files`, `approved_http_get_can_return_response_bytes`).
- [x] HTTP execution returns response objects with `.status`, `.ok`, and `.headers`, while builder terminal helpers return direct `.text()`, `.json()`, `.bytes()`, and `.save(path)` results (`approved_http_get_executes_query_headers_and_json_response`, `approved_http_get_can_return_response_bytes`, `approved_http_post_sends_json_body_and_saves_response`).
- [x] `.save(path)` writes the response body to disk and returns metadata including path, status, headers, and byte count after real execution lands (`approved_http_post_sends_json_body_and_saves_response`).

### Command builder library contract

- [x] `cli.<program>(...args)` returns a lazy command builder rather than eagerly requesting approval (`cli_program_proxy_returns_lazy_command_builder`).
- [x] `run.<program>(...args)` executes a host command without stdout/stderr capture by default (`approved_run_program_proxy_executes_without_capturing_output`).
- [x] Command builder `.run()` preserves the existing approval request shape for `cli.<program>` (`cli_command_builder_run_returns_command_approval`).
- [x] Command builders include requested stdout, stderr, and stdin handling in approval metadata (`cli_command_builder_includes_io_metadata_in_approval`).
- [x] `.run()` executes a command builder and returns structured status for a command (`cli_command_builder_run_returns_command_approval`, `approved_cli_command_explicitly_captures_stdout_stderr_and_exit_status`).
- [x] The internal approved execution path can run scalar-argv commands and return `{ program, args, exitCode, success }` (`approved_cli_command_explicitly_captures_stdout_stderr_and_exit_status`).
- [x] `hostrun_eval` uses Hostrun's approved execution path for `cli.*` in adapter execution (`executor_runs_approved_cli_command`, `approved_cli_command_explicitly_captures_stdout_stderr_and_exit_status`).
- [x] `.spawn()` starts a command and returns process/stream handles (`approved_cli_command_spawn_returns_handle_and_waits_for_output`).
- [x] Spawned process handles expose `id`, `pid`, `stdout`, `stderr`, `.wait()`, and `.kill()` (`approved_cli_command_spawn_returns_handle_and_waits_for_output`, `approved_cli_command_spawn_can_kill_process_handle`).
- [x] Spawned processes are tracked per Hostrun session and can be killed through the returned handle (`approved_cli_command_spawn_can_kill_process_handle`).
- [x] `stdout.capture()` captures bounded text for model-visible results, and `stderr.capture()` captures stderr text in explicit status results (`approved_cli_command_explicitly_captures_stdout_stderr_and_exit_status`, `approved_cli_command_bounds_captured_output`).
- [x] `stdout.toFile(path)` redirects stdout to a host file (`approved_cli_command_redirects_stdout_to_file`).
- [x] `stdout.tee(path)` writes full stdout to a file while keeping bounded captured text visible in the result (`approved_cli_command_tees_stdout_to_file_and_captures_text`, `approved_cli_command_bounds_captured_output`).
- [x] `stderr.toStdout()` and `combined.capture()` support common stderr/stdout composition (`approved_cli_command_can_redirect_stderr_to_stdout`, `approved_cli_command_captures_stderr_and_combined_output`).
- [x] `stdout.text()` returns captured stdout text (`approved_cli_command_captures_stdout_text`, `command_builder_text_shortcut_executes_stdout_without_run`).
- [x] `stdout.lines()` returns captured stdout split into lines (`approved_cli_command_pipes_structured_stdin_to_process`).
- [x] Output terminal selectors such as `stdout.text()`, `stdout.lines()`, and `stdout.json()` execute directly; callers must not chain `.run()` after them (`command_builder_text_shortcut_executes_stdout_without_run`, `approved_cli_command_parses_structured_stdout`).
- [x] Builder-level `.text()` terminal selector defaults to stdout and returns the selected stdout value directly, so `cli.ls().text().trim()` works (`command_builder_text_shortcut_executes_stdout_without_run`).
- [x] `run.<program>()` executes without capture, while `cli.<program>()` remains the command-builder form (`run_program_proxy_executes_without_capture`, `approved_run_program_proxy_executes_without_capturing_output`).
- [x] `stdin.text(str)`, `stdin.file(path)`, `stdin.json(value)`, `stdin.yaml(value)`, `stdin.csv(rows)`, and `stdin.lines(values)` provide explicit stdin sources (`cli_command_builder_includes_io_metadata_in_approval`, `host_cd_applies_to_relative_stdio_redirects_rg_and_fd_helpers`, `approved_cli_command_pipes_structured_stdin_to_process`, `approved_cli_command_serializes_structured_stdin_sources`).
- [x] The approved `cli.*` execution path supports stdout text, stdout lines, stdout file redirects, stderr text, combined capture, stderr-to-stdout composition, line-based stdin, and structured JSON/YAML/CSV/JSONL stdin (`approved_cli_command_captures_stdout_text`, `approved_cli_command_redirects_stdout_to_file`, `approved_cli_command_captures_stderr_and_combined_output`, `approved_cli_command_can_redirect_stderr_to_stdout`, `approved_cli_command_pipes_structured_stdin_to_process`, `approved_cli_command_serializes_structured_stdin_sources`, `approved_cli_command_parses_structured_stdout`).
- [x] Command builders preserve explicit `stdin.yaml`, `stdin.csv`, `stdin.tsv`, and `stdin.jsonLines` metadata in approval requests; `stdin.jsonl` normalizes to JSON-lines metadata (`command_builder_preserves_structured_stdin_sources`, `command_builder_preserves_all_structured_stdin_metadata`).
- [x] The approved `cli.*` execution path can feed a downstream command from an upstream command's stdout or stderr stream handle (`approved_cli_command_pipes_from_upstream_stdout_and_stderr`).
- [x] A downstream command can pipe from an upstream stream handle, e.g. `cli.cat().stdin(cli.rclone(...).stdout).run()` (`approved_cli_command_pipes_from_upstream_stdout_and_stderr`).
- [x] Named upstream command handles can be reused for piping, e.g. `const result = cli.rclone(...); cli.cat().stdin(result.stdout).run()` (`cli_command_builder_can_pipe_from_named_stdout_handle`).
- [x] A downstream command can pipe either upstream stdout or upstream stderr into stdin (`approved_cli_command_pipes_from_upstream_stdout_and_stderr`).
- [x] Piped command graphs start producer and consumer commands concurrently enough to handle large upstream streams without pre-buffering the producer output (`approved_cli_command_pipe_handles_large_upstream_stream`).
- [x] Approval text for command graphs includes argv and pipe shape in a readable form without using a shell internally (`cli_command_builder_can_pipe_from_named_stdout_handle`).
- [x] Command graph results include command exit codes and fail the graph if an upstream command fails (`approved_cli_command_graph_reports_upstream_failures`).
- [x] Captured stdout output has bounded size and explicit `{bytes, capturedBytes, truncated}` metadata (`approved_cli_command_bounds_captured_output`).

### Structured data and collections

- [x] Keep JSON manipulation deliberately small: native `JSON.parse` / `JSON.stringify`, `.stdout.json()`, `str.json()`, HTTP response `.json()`, and JSON stdin/file serialization (`string_helpers_parse_lines_json_and_json_lines`, `approved_cli_command_parses_structured_stdout`, `approved_http_get_executes_query_headers_and_json_response`, `command_builder_preserves_structured_stdin_sources`, `fs_write_json_serializes_pretty_json_before_approval`).
- [x] Provide string helpers for `str.json()` and `str.jsonLines()` (`string_helpers_parse_lines_json_and_json_lines`).
- [x] Support JSONL, YAML, and CSV parsing from command output and strings (`string_helpers_parse_csv_tsv_and_jsonl`, `approved_cli_command_parses_structured_stdout`).
- [x] Support JSON, JSONL, CSV, and TSV parsing from command stdout output (`approved_cli_command_parses_structured_stdout`).
- [x] Support JSONL, YAML, and CSV serialization to stdin and files (`command_builder_preserves_structured_stdin_sources`, `fs_write_tsv_and_json_lines_serialize_before_approval`).
- [x] Support `str.jsonl()` as an alias for JSONL parsing (`string_helpers_parse_csv_tsv_and_jsonl`).
- [x] Support CSV and TSV parsing from strings with `str.csv()` and `str.tsv()` (`string_helpers_parse_csv_tsv_and_jsonl`).
- [x] Support TSV and JSONL serialization to files with `fs.writeTsv` and `fs.writeJsonLines` (`fs_write_tsv_and_json_lines_serialize_before_approval`).
- [x] Support serialization helpers from JSON-compatible values and arrays to JSON, YAML, TOML, CSV, TSV, JSONL, and Markdown table text (`conversion_helpers_serialize_json_yaml_csv_tsv_and_jsonl`).
- [x] Provide object/table projection helpers for common `nu`/`jq` workflows: `get`, `select`, `reject`, `rename`, `insert`, `update`, `merge`, `columns`, `values`, and entry iteration (`object_table_projection_helpers_do_not_mutate_inputs`).
- [x] Object/table projection helpers are non-mutating and support dotted paths for nested field access (`object_table_projection_helpers_do_not_mutate_inputs`).
- [x] Provide collection cleanup/shape helpers: `flatten`, `compact`, `default`, `wrap`, `transpose`, and `enumerate` (`collection_shape_helpers_are_non_mutating`).
- [x] Provide predicates and reducers: `isEmpty`, `isNotEmpty`, `any`, `all`, `sum`, `avg`, `min`, `max`, and `round` (`collection_shape_helpers_are_non_mutating`, `collection_reducer_helpers_ignore_non_numeric_values`).
- [x] Array `any` and `all` support truthiness, exact-value matching, and callback predicates (`collection_shape_helpers_are_non_mutating`).
- [x] Arrays provide generic `groupBy`, `countBy`, `uniqueBy`, and `sortBy` helpers for object rows and projected values (`collection_group_count_unique_and_sort_helpers_project_records`).
- [x] Provide text helpers for common shell replacements: `splitRow`, `splitColumn`, `splitWords`, `cut`, `joinText`, `trimmed`, `replaceText`, `lineCount`, `wordCount`, `byteCount`, `head`, and `tail` (`text_helpers_cover_common_head_tail_split_and_replace_workflows`).
- [x] Arrays provide `head`, `tail`, and `joinText` helpers for line-list workflows (`text_helpers_cover_common_head_tail_split_and_replace_workflows`).
- [x] Provide path helpers for common filesystem text transforms: `path.join`, `path.basename`, `path.dirname`, and `path.parse` (`path_helpers_cover_join_basename_dirname_and_parse`).
- [x] Provide byte helpers for binary inspection: UTF-8 byte arrays, byte length, and byte ranges over strings and byte arrays (`byte_helpers_expose_utf8_bytes_and_ranges`).
- [x] Provide numeric byte decoding helpers for common binary inspection: `u16le`, `u16be`, `u32le`, `u32be`, `i32le`, and `i32be` (`byte_helpers_expose_utf8_bytes_and_ranges`).
- [x] Provide date helpers for common shell replacements: `date.now`, `date.parse`, `date.format`, and `date.humanize` (`date_now_returns_current_utc_iso_timestamp`, `date_helpers_parse_format_and_humanize_utc_dates`).
- [x] Provide non-mutating string-array helpers: `containing`, `notContaining`, `startsWith`, `endsWith`, `matching`, `notMatching`, `glob`, `notGlob`, `first`, `last`, `take`, `unique`, `sorted`, `reversed`, `lengths`, `bytes`, `lower`, and `upper` (`keeps_live_ctx_objects_across_evaluations`, `array_helpers_filter_and_transform_strings_without_mutating`).
- [x] `glob` and `notGlob` use case-sensitive path-glob matching with `*`, `?`, and `**` (`array_helpers_filter_and_transform_strings_without_mutating`).
- [x] Provide scalar helpers where they improve agent readability: `lines`, `bytes`, `lower`, `upper`, and `chars` (`string_helpers_parse_lines_json_and_json_lines`).
- [x] Provide `sqlite.query(database, sql)` and `kubectl.get(resource, options)` lazy command wrappers for common JSON-output CLI inspection workflows (`sqlite_query_wrapper_builds_json_sqlite_command`, `kubectl_get_wrapper_builds_json_get_command`).
- [x] `str.lines(start, end)` returns 1-based inclusive line ranges for sed-style line selection (`string_helpers_parse_lines_json_and_json_lines`).
- [x] Arrays provide `.lineRange(start, end)` for 1-based inclusive ranges over existing line arrays (`array_helpers_filter_and_transform_strings_without_mutating`).
- [x] Provide whitespace field parsing with 1-based fields: `lines.fields(separator = /\s+/)` (`fields_helper_formats_text_and_object_templates`).
- [x] Provide template formatting for field rows: `lines.fields().format("user:{1} prefix:{3|substr:0,7}")` (`fields_helper_formats_text_and_object_templates`).
- [x] Provide object template formatting for field rows: `lines.fields().format({ user: "{1}", prefix: "{3|substr:0,7}" })` (`fields_helper_formats_text_and_object_templates`).
- [x] Template placeholders support one transform from `trim`, `lower`, `upper`, `substr`, `replace`, `basename`, and `dirname` (`fields_helper_formats_text_and_object_templates`).
- [x] Provide whitespace field parsing, `field(n)`, string template formatting, object template formatting, and single placeholder transforms (`fields_helper_formats_text_and_object_templates`).
- [x] Table helpers include `groupBy`, `sortBy`, `uniqueBy`, and `countBy`; selectors accept 1-based field numbers and field templates with transforms (`fields_helper_groups_counts_uniques_and_sorts_by_selectors`).
- [x] `groupBy` returns `{ key, rows }`, `countBy` returns `{ key, count }`, and grouped/count/unique helpers preserve first-appearance order (`fields_helper_groups_counts_uniques_and_sorts_by_selectors`).

### Transcript and UX

- [x] Default missing `session_id` to the thread's default Hostrun session (`executor_defaults_missing_session_id_to_thread_session`, `executor_reuses_default_session_when_session_id_is_omitted` in `codex-rs/hostrun-adapter/src/tool_bundle.rs`).
- [x] Keep accepting `session_id` internally for compatibility even though the public schema only requires `code` (`executor_reuses_one_quickjs_session_across_calls` in `codex-rs/hostrun-adapter/src/tool_bundle.rs`).

## How it works

- `docs/wiki/systems/hostrun.md` - intended system overview and runtime architecture.

## Implementation inventory

- `codex-rs/Cargo.toml` — includes `hostrun-adapter` as a workspace member and points the `hostrun` workspace dependency at sibling path `../../hostrun`.
- `codex-rs/hostrun-adapter/Cargo.toml` — Codex adapter crate manifest.
- `codex-rs/hostrun-adapter/src/lib.rs` — adapter exports.
- `codex-rs/hostrun-adapter/src/tool_bundle.rs` — intended Codex `hostrun_eval` tool schema and executor adapter.
- `codex-rs/hostrun-adapter/src/tool_contributor.rs` — intended Codex feature-gated tool and prompt contribution.
- `docs/wiki/systems/hostrun.md` — intended architecture notes; needs reconciliation with actual repo state.

## Tests asserting this spec

- `/home/osso/Repos/hostrun/src/session_tests.rs` — persistent `ctx`, approvals, console capture, strings/arrays, field/table helpers, HTTP approval and policy metadata, and session separation.
- `/home/osso/Repos/hostrun/src/extraction_tests.rs` — standalone package dependency boundary, registry dependency versions, personal-rule/API-instruction split, MCP binary alias, README lift-out checklist, and shared `hostrun_eval` parser/runner.
- `/home/osso/Repos/hostrun/src/mcp_server.rs` — MCP tool schema, pending-approval library server behavior, stdio AutoApprove default, and MCP eval/session behavior.
- `/home/osso/Repos/hostrun/src/cwd_tests.rs` — `host.cwd()` / `host.cd()` plus relative fs, cli, stdin file, output redirect, `rg`, and `fd` resolution.
- `/home/osso/Repos/hostrun/src/fs_execution_tests.rs` — approved fs helpers, glob/open parsing, and file patch/replace helpers.
- `/home/osso/Repos/hostrun/src/command_execution_tests.rs` — approved command execution, capture/redirect/stdin/spawn/process behavior, and command graph execution.
- `/home/osso/Repos/hostrun/src/cli_wrapper_tests.rs` — command-builder wrappers including `run.*`, sudo/authsudo, ssh, browser, sqlite, and kubectl.
- `/home/osso/Repos/hostrun/src/http_execution_tests.rs` — real HTTP execution, method wrappers, bodies, response helpers, redirects, timeout/retry behavior, TLS invalid-certificate handling, errors, bytes, save, and cookies.
- `/home/osso/Repos/hostrun/src/structured_data_tests.rs`, `/home/osso/Repos/hostrun/src/structured_write_tests.rs`, `/home/osso/Repos/hostrun/src/collection_tests.rs`, `/home/osso/Repos/hostrun/src/text_tests.rs`, `/home/osso/Repos/hostrun/src/path_tests.rs`, `/home/osso/Repos/hostrun/src/byte_tests.rs`, `/home/osso/Repos/hostrun/src/date_tests.rs`, and `/home/osso/Repos/hostrun/src/projection_tests.rs` — structured data, collection, text, path, byte, date, and projection helper contracts. Exact helper coverage includes `byte_helpers_expose_utf8_bytes_and_ranges` for `i32be` and `date_now_returns_current_utc_iso_timestamp` for `date.now`.
- `/home/osso/Repos/hostrun/src/tmp_tests.rs` — temp file/dir handles and cleanup.
- `/home/osso/Repos/hostrun/src/rg_execution_tests.rs`, `/home/osso/Repos/hostrun/src/github_pr_tests.rs`, and `/home/osso/Repos/hostrun/src/git_commit_tests.rs` — rg, GitHub PR, and git commit helper contracts.
- `codex-rs/hostrun-adapter/src/tool_bundle.rs` — `hostrun_eval` schema, standalone Hostrun checkout dependency, QuickJS execution, session reuse, default session id, native output-sink forwarding, console/sheetjs/helpers, and approved cli/fs helper behavior.
- `codex-rs/hostrun-adapter/src/tool_contributor.rs` — feature-gated tool contribution, prompt contribution, workspace adapter installation, and session-store reuse.

## Validated with

- `cargo test` in `/home/osso/Repos/hostrun`
- `cargo test standalone_manifest_uses_registry_dependency_versions` in `/home/osso/Repos/hostrun`
- `cargo test byte_helpers_expose_utf8_bytes_and_ranges` in `/home/osso/Repos/hostrun`
- `cargo test date_now_returns_current_utc_iso_timestamp` in `/home/osso/Repos/hostrun`
- `cargo test approved_http_method_wrappers_execute_common_verbs` in `/home/osso/Repos/hostrun`
- `cargo test approved_run_program_proxy_executes_without_capturing_output` in `/home/osso/Repos/hostrun`
- `cargo test approved_cli_command_pipe_handles_large_upstream_stream` in `/home/osso/Repos/hostrun`
- `just test -p codex-hostrun-adapter`

## Out of scope

- Shell compatibility. Hostrun command execution is argv/graph based and should not try to parse arbitrary shell syntax.
- Replacing direct repo-native commands such as `cargo test`, `git`, package managers, deploy scripts, or project CLIs when direct execution is clearer.
- TUI exec-style transcript cells for `hostrun_eval`. The current Codex extension
  tool API does not pass a core `ToolExecutionContext` or transcript-event sink
  into extension tool handlers; Hostrun exposes the executed JavaScript in the
  tool result, and native stdout/stderr forwarding is tested at the
  `codex_tool_api` adapter layer.
- A security sandbox for arbitrary JavaScript libraries. Hostrun host effects must go through explicit, approval-gated capabilities.
- Rebase-risk tracking. During merge planning, confirm Hostrun feature gating,
  public tool naming, session reuse, and approval-gated helper behavior with the
  tests listed above.
