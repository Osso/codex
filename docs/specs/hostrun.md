# Hostrun

Hostrun is a stateful JavaScript host-execution runtime. Its reusable runtime
and stdio MCP server live in the standalone `https://github.com/Osso/hostrun`
repository; Codex-specific extension/tool
integration lives in `codex-rs/hostrun-adapter`, with app-server registration in
`codex-rs/app-server`. Codex exposes a `hostrun_eval` tool when the experimental
`hostrun` feature is enabled and contributes the model-visible library
instructions for that tool at thread start. How the runtime is wired internally
belongs in `docs/wiki/systems/hostrun.md`.

## What it must do

Extraction boundary:

- [ ] Keep Hostrun's core execution context independent from Codex tool APIs so
  the QuickJS runtime can move to a standalone Hostrun repository.
- [ ] Keep `hostrun_eval` argument parsing and session dispatch in Hostrun-local
  code shared by the Codex adapter and the stdio MCP server.
- [ ] Default the standalone stdio MCP server to pending approval for host
  operations instead of auto-approving commands, filesystem writes, HTTP calls,
  or remote mutations.
- [ ] Move Codex extension/tool integration into `codex-hostrun-adapter`, leaving
  Hostrun free of `codex-extension-api` and `codex-tool-api` dependencies.
- [ ] Document local stdio MCP installation for Claude Code in
  `/home/osso/Repos/hostrun/README.md`.
- [ ] Provide `hostrun-mcp` as the standalone stdio MCP binary name, while
  keeping `codex-hostrun-mcp` as a compatibility alias.
- [ ] Add standalone package metadata and a lift-out checklist to
  `/home/osso/Repos/hostrun/README.md`.
- [ ] Create a local standalone Hostrun package proof at
  `/home/osso/Repos/hostrun` with normal dependency versions, package name
  `hostrun`, `hostrun-mcp`, and the `codex-hostrun-mcp` compatibility alias.
- [ ] Point Codex's `codex-hostrun-adapter` at the standalone Hostrun package
  with the workspace dependency pinned to `https://github.com/Osso/hostrun`.
- [ ] Keep Codex's Hostrun adapter in Codex so `hostrun_eval` continues to use
  native exec/progress display events.
- [ ] Ship a separate stdio MCP server for Claude and other MCP clients, with
  host-specific progress and approval behavior documented as different from the
  Codex native adapter.

### Feature gating and prompt contribution

- [ ] Hide `hostrun_eval` unless the experimental `hostrun` feature is enabled.
- [ ] Register Hostrun as a thread-start contributor so feature state is captured per thread.
- [ ] Register Hostrun as a prompt contributor when enabled.
- [ ] Contribute Hostrun library instructions only when the feature is enabled.
- [ ] Keep the `hostrun_eval` tool schema minimal: the public input is `code`.
- [ ] Keep Hostrun API details out of personal rule files; rule files describe when to prefer Hostrun, while contributed instructions describe the Hostrun library surface.

### Persistent JavaScript session

- [ ] Evaluate JavaScript in a persistent QuickJS session.
- [ ] Keep `globalThis.ctx` live across evaluations in the same session.
- [ ] Contributed instructions explicitly tell the model that `ctx` survives across later `hostrun_eval` calls and later assistant turns in the same Codex thread.
- [ ] Keep separate `ctx` state per session id.
- [ ] Preserve `ctx` after normal JavaScript exceptions.
- [ ] Return the executed code in the result for transcript visibility.
- [ ] Capture `console.log`, `console.info`, `console.warn`, `console.error`, and `console.debug` in the result.
- [ ] Provide `Array.prototype.containing(needle)` for substring filtering.
- [ ] Expose `host.cwd()` and `host.cd(path)` for persistent per-session cwd state.
- [ ] Resolve relative Hostrun file paths, command working directories, command stdin files, output redirects, `rg.*`, and `fd.*` helpers against the session cwd.

### Approval-gated host library

- [ ] Expose `tools.fs.write({ path, content })` as an approval-gated host file-write request.
- [ ] Expose `tools.rclone.deletefile({ target })` as an approval-gated rclone delete request.
- [ ] Expose `cli.<program>(...args)` as an approval-gated host command request.
- [ ] Preserve `cli.<program>` arguments as argv-style data rather than shell text.
- [ ] Include the command program and arguments in the approval request for `cli.<program>`.
- [ ] Expose `which(program)` as a lazy command-builder helper for common PATH checks.
- [ ] Prefer public `fs.write` and `rclone.deletefile` in contributed instructions instead of their `tools.*` bridge forms.
- [ ] Expose `tools.github.createPR(options)` as a safe GitHub PR helper that runs `gh pr create` with Markdown body content passed via `--body-file -` stdin instead of shell-escaped `--body` strings.
- [ ] Reject literal escaped newline sequences in `tools.github.createPR({ body })` by default so PR bodies do not publish visible `\n` text when the caller meant Markdown line breaks.
- [ ] Expose `tools.git.commit(options)` as a safe Git commit helper that runs `git commit --file -` with commit message content passed through stdin instead of shell heredocs or command substitution.
- [ ] Reject literal escaped newline sequences in `tools.git.commit({ body })` by default so commit messages do not contain visible `\n` text when the caller meant real line breaks.
- [ ] Expose `fs.write(path, content)`, `fs.read(path)`, `fs.exists(path)`, and `fs.remove(path)` as approval-gated file helpers.
- [ ] `hostrun_eval` executes approved `fs.write`, `fs.read`, `fs.exists`, and `fs.remove` operations after the tool invocation has passed its pre-tool approval layer.
- [ ] Expose `fs.write(path, content)` as an approval-gated file-write helper.
- [ ] Expose `fs.glob(pattern, options)` as an approval-gated filesystem glob helper with optional file/directory filtering.
- [ ] Expose `fs.open(path, options)` as a readable `fs.read` wrapper that parses JSON, JSONL, YAML, CSV, and TSV by extension or explicit format.
- [ ] Expose `fs.writeJson(path, value)`, `fs.writeYaml(path, value)`, and `fs.writeCsv(path, rows)` for structured file writes.
- [ ] Expose `tmp.file(prefix)` and `tmp.dir(prefix)` with automatic cleanup and explicit `.cleanup()` support.
- [ ] Expose `tmp.file(prefix, options)` and `tmp.dir(prefix)` handles with deterministic `/tmp/hostrun-*` paths and approval-gated explicit `.cleanup()`.
- [ ] `tmp.file` handles support approval-gated `.write`, `.writeJson`, `.writeYaml`, and `.writeCsv`.
- [ ] Approved Hostrun sessions track temp handles and remove existing temp files/dirs when the session is dropped, including after JavaScript evaluation errors.
- [ ] Expose `rclone.deletefile(target)` and `rclone.lsf(target, options)` as readable wrappers for common rclone workflows.
- [ ] Expose `rclone.deletefile(target)` as an approval-gated rclone delete helper.
- [ ] Expose `rclone.lsf(target, options)` as a lazy command-builder wrapper.
- [ ] Expose `fd.find`, `fd.files`, and `fd.dirs` as readable wrappers around `fdfind`/`fd`.
- [ ] Expose `fd.find`, `fd.files`, and `fd.dirs` as lazy command-builder wrappers.
- [ ] Expose `rg.search`, `rg.files`, and `rg.matches` as readable wrappers around ripgrep, including structured match parsing where possible.
- [ ] Expose `rg.search`, `rg.files`, and `rg.matches` as lazy command-builder wrappers.
- [ ] `rg.files(...)` returns matching path strings after approved execution, and `rg.matches(...)` parses `rg --json` output into structured match objects.
- [ ] Execute approved `cli.<program>` requests on the host and return exit status plus stdout/stderr handles or captured text.

### HTTP client

- [ ] Expose `http.request(method, url, options)` as an approval-gated HTTP request builder for common API workflows without curl flags.
- [ ] Expose method wrappers: `http.get`, `http.post`, `http.put`, `http.patch`, `http.delete`, and `http.head`.
- [ ] Preserve request headers in approval metadata, e.g. `{ headers: { Accept: "application/json" } }`.
- [ ] Preserve query params in approval metadata, e.g. `{ query: { q: "hostrun", limit: 20 } }`.
- [ ] Validate exactly one body source per request: `json`, `form`, `body`, `file`, or `multipart`.
- [ ] `json: value` sends `JSON.stringify(value)` and sets JSON content/accept headers unless overridden.
- [ ] `form: object` sends `application/x-www-form-urlencoded`.
- [ ] `body: string|bytes` sends the raw request body and leaves content type to the caller.
- [ ] `file: path` sends file bytes as the whole request body.
- [ ] Preserve `multipart: object` fields and file-part metadata in approval metadata.
- [ ] Redact bearer/basic/header-token auth secrets from approval metadata.
- [ ] Support timeout, retry policy, redirect policy, and TLS options with readable defaults.
- [ ] `throwOnError: true` turns non-2xx HTTP responses into JavaScript evaluation errors.
- [ ] Expose response intent helpers `.text()`, `.json()`, `.bytes()`, `.save(path)`, and `.run()` in approval metadata.
- [ ] `hostrun_eval` executes approved HTTP requests for common methods with query parameters, headers, bearer/basic auth, JSON/form/raw/file bodies, and response text/json/bytes/save handling.
- [ ] Response objects expose `.status`, `.ok`, `.headers`, `.text()`, `.json()`, `.bytes()`, and `.save(path)` after real execution lands.
- [ ] `.save(path)` streams the response body to disk and returns metadata including path, status, headers, and byte count after real execution lands.

### Command builder library contract

- [ ] `cli.<program>(...args)` returns a lazy command builder rather than eagerly requesting approval.
- [ ] `run.<program>(...args)` executes a host command without stdout/stderr capture by default.
- [ ] Command builder `.run()` preserves the existing approval request shape for `cli.<program>`.
- [ ] Command builders include requested stdout/stderr/stdin/combined handling in approval metadata.
- [ ] `.run()` executes a command builder and returns structured status for each command in the execution graph.
- [ ] `.complete()` runs a single command and captures stdout, stderr, exit code, and success status without hiding nonzero exits.
- [ ] The internal approved execution path can run scalar-argv commands and return `{ program, args, exitCode, success }`.
- [ ] `hostrun_eval` uses the approved execution path for `cli.*` after the tool invocation has passed its pre-tool approval layer.
- [ ] `.spawn()` starts a command and returns process/stream handles.
- [ ] Spawned process handles expose `id`, `pid`, `stdout`, `stderr`, `.wait()`, and `.kill()`.
- [ ] Spawned processes are tracked per Hostrun session and cleaned up when the session drops.
- [ ] `stdout.capture()` and `stderr.capture()` capture bounded text for model-visible results.
- [ ] `stdout.toFile(path)` and `stderr.toFile(path)` redirect output to host files.
- [ ] `stdout.tee(path)`, `stderr.tee(path)`, and `combined.tee(path)` write full output to a file while keeping bounded captured text visible in the result.
- [ ] `stderr.toStdout()`, `combined.capture()`, and `combined.toFile(path)` support common stderr/stdout composition.
- [ ] `stdout.text()` returns captured stdout text.
- [ ] `stdout.lines()` returns captured stdout split into lines.
- [ ] Output terminal selectors such as `stdout.text()`, `stdout.lines()`, and `stdout.json()` execute directly; callers must not chain `.run()` after them.
- [ ] Builder-level terminal selectors default to stdout and return the selected stdout value directly, so `cli.ls().text().trim()` works.
- [ ] Use `run.<program>()` as the preferred no-capture command form; keep `cli.<program>()` for builder workflows.
- [ ] `stdin.text(str)`, `stdin.file(path)`, `stdin.json(value)`, `stdin.yaml(value)`, `stdin.csv(rows)`, and `stdin.lines(values)` provide explicit stdin sources.
- [ ] The approved `cli.*` execution path supports stdout text, stdout lines, stdout file redirects, stderr text, combined capture, stderr-to-stdout composition, line-based stdin, and structured JSON/YAML/CSV/JSONL stdin.
- [ ] Command builders preserve explicit `stdin.yaml`, `stdin.csv`, `stdin.tsv`, `stdin.jsonLines`, and `stdin.jsonl` metadata in approval requests.
- [ ] The approved `cli.*` execution path can feed a downstream command from an upstream command's stdout or stderr stream handle.
- [ ] A downstream command can pipe from an upstream stream handle, e.g. `cli.cat().stdin(cli.rclone(...).stdout).run()`.
- [ ] Named upstream command handles can be reused for piping, e.g. `const result = cli.rclone(...); cli.cat().stdin(result.stdout).run()`.
- [ ] A downstream command can pipe either upstream stdout or upstream stderr into stdin.
- [ ] Piped command graphs start producer and consumer commands concurrently.
- [ ] Approval text for command graphs includes argv and redirect/pipe shape in a readable form without using a shell internally.
- [ ] Command graph results include every command's exit code and fail the graph if any command fails unless explicitly configured otherwise.
- [ ] Captured stdout/stderr/combined output have bounded size and explicit `{bytes, capturedBytes, truncated}` metadata.

### Structured data and collections

- [ ] Keep JSON manipulation deliberately small: native `JSON.parse` / `JSON.stringify`, `.stdout.json()`, `str.json()`, HTTP response `.json()`, and JSON stdin/file serialization.
- [ ] Provide string helpers for `str.json()` and `str.jsonLines()`.
- [ ] Support JSONL, YAML, and CSV parsing from command output and strings.
- [ ] Support JSON, JSONL, CSV, and TSV parsing from command stdout/stderr/combined output.
- [ ] Support JSONL, YAML, and CSV serialization to stdin and files.
- [ ] Support `str.jsonl()` as an alias for JSONL parsing.
- [ ] Support CSV and TSV parsing from strings with `str.csv()` and `str.tsv()`.
- [ ] Support TSV and JSONL serialization to files with `fs.writeTsv`, `fs.writeJsonLines`, and `fs.writeJsonl`.
- [ ] Support conversion helpers between JSON-compatible values, YAML, TOML, CSV, JSONL, arrays, Markdown tables, and table objects.
- [ ] Provide object/table projection helpers for common `nu`/`jq` workflows: `get`, `select`, `reject`, `rename`, `insert`, `update`, `merge`, `columns`, `values`, and entry iteration.
- [ ] Object/table projection helpers are non-mutating and support dotted paths for nested field access.
- [ ] Provide collection cleanup/shape helpers: `flatten`, `compact`, `default`, `wrap`, `transpose`, and `enumerate`.
- [ ] Provide predicates and reducers: `isEmpty`, `isNotEmpty`, `any`, `all`, `sum`, `avg`, `min`, `max`, and `round`.
- [ ] Array `any` and `all` support truthiness, exact-value matching, and callback predicates.
- [ ] Arrays provide generic `groupBy`, `countBy`, `uniqueBy`, and `sortBy` helpers for object rows and projected values.
- [ ] Provide text helpers for common shell replacements: `splitRow`, `splitColumn`, `splitWords`, `cut`, `joinText`, `trimmed`, `replaceText`, `lineCount`, `wordCount`, `byteCount`, `head`, and `tail`.
- [ ] Arrays provide `head`, `tail`, and `joinText` helpers for line-list workflows.
- [ ] Provide path helpers for common filesystem text transforms: `path.join`, `path.basename`, `path.dirname`, and `path.parse`.
- [ ] Provide byte helpers for binary inspection: UTF-8 byte arrays, byte length, and byte ranges over strings and byte arrays.
- [ ] Provide numeric byte decoding helpers for common binary inspection: `u16le`, `u16be`, `u32le`, `u32be`, `i32le`, and `i32be`.
- [ ] Provide date helpers for common shell replacements: `date.now`, `date.parse`, `date.format`, and `date.humanize`.
- [ ] Provide non-mutating string-array helpers: `containing`, `notContaining`, `startsWith`, `endsWith`, `matching`, `notMatching`, `glob`, `notGlob`, `first`, `last`, `take`, `unique`, `sorted`, `reversed`, `lengths`, `bytes`, `lower`, and `upper`.
- [ ] Provide string-array helpers for `containing`, `notContaining`, `startsWith`, `endsWith`, `matching`, `notMatching`, `glob`, `notGlob`, `first`, `last`, `take`, `unique`, `lengths`, `bytes`, `lower`, `upper`, `sorted`, and `reversed`.
- [ ] `glob` and `notGlob` use case-sensitive path-glob matching with `*`, `?`, and `**`, without shell expansion.
- [ ] Provide scalar helpers where they improve agent readability: `lines`, `bytes`, `lower`, `upper`, and `chars`; use JavaScript's native `.length` property for string length.
- [ ] Provide `sqlite.query(database, sql)` and `kubectl.get(resource, options)` lazy command wrappers for common JSON-output CLI inspection workflows.
- [ ] Provide scalar helpers for `lines`, `bytes`, `lower`, `upper`, and `chars`.
- [ ] `str.lines(start, end)` returns 1-based inclusive line ranges for sed-style line selection.
- [ ] Arrays provide `.lineRange(start, end)` for 1-based inclusive ranges over existing line arrays.
- [ ] Provide whitespace field parsing with 1-based fields: `lines.fields(separator = /\s+/)`.
- [ ] Provide template formatting for field rows: `lines.fields().format("user:{1} prefix:{3|substr:0,7}")`.
- [ ] Provide object template formatting for field rows: `lines.fields().format({ user: "{1}", prefix: "{3|substr:0,7}" })`.
- [ ] Template transforms include `trim`, `lower`, `upper`, `substr`, `replace`, `basename`, and `dirname`.
- [ ] Provide whitespace field parsing, `field(n)`, string template formatting, object template formatting, and template transforms.
- [ ] Table helpers include `groupBy`, `sortBy`, `uniqueBy`, and `countBy`; selectors accept 1-based field numbers and field templates with transforms.
- [ ] `groupBy` returns `{ key, rows }`, `countBy` returns `{ key, count }`, and grouped/count/unique helpers preserve first-appearance order.

### Transcript and UX

- [ ] Emit exec-style begin/end transcript events for `hostrun_eval`.
- [ ] Show the JavaScript code being evaluated in the transcript, similar to how shell commands are shown.
- [ ] Default missing `session_id` to the thread's default Hostrun session.
- [ ] Keep accepting `session_id` internally for compatibility even though the public schema only requires `code`.

## How it works

- `docs/wiki/systems/hostrun.md` - intended system overview and runtime architecture.

## Implementation inventory

- `/home/osso/Repos/hostrun/src/lib.rs` — public Hostrun crate types and re-exports.
- `/home/osso/Repos/hostrun/src/session.rs` — embedded QuickJS session, `ctx`, console capture, `tools.*`, and `cli.*` approval request generation.
- `/home/osso/Repos/hostrun/src/eval_tool.rs` — shared `hostrun_eval` argument parsing and session dispatch.
- `/home/osso/Repos/hostrun/src/mcp_server.rs` — standalone stdio MCP server for non-Codex hosts.
- `codex-rs/hostrun-adapter/src/tool_bundle.rs` — Codex `hostrun_eval` tool schema and executor adapter.
- `codex-rs/hostrun-adapter/src/tool_contributor.rs` — Codex feature-gated tool and prompt contribution.
- `codex-rs/core/src/tools/handlers/extension_tools.rs` — transcript event handling for extension tools, including Hostrun eval display.
- `codex-rs/app-server/src/extensions.rs` — app-server extension registry wiring for the experimental Hostrun feature.
- `/home/osso/Repos/hostrun/js/src/hostrun-session.ts` — earlier JavaScript QuickJS session prototype and tests.
- `/home/osso/Repos/hostrun/js/src/runner.ts` — earlier JSON/JSONL runner prototype.

## Tests asserting this spec

- `/home/osso/Repos/hostrun/src/session.rs`:
  - `keeps_live_ctx_objects_across_evaluations`
  - `keeps_ctx_alive_after_normal_exception`
  - `builds_fs_write_approval_request`
  - `builds_cli_command_approval_request`
  - `preserves_cli_command_arguments`
  - `captures_console_messages_and_echoes_executed_code`
  - `store_keeps_ctx_per_session`
- `/home/osso/Repos/hostrun/src/session_tests.rs`:
  - `array_helpers_filter_and_transform_strings_without_mutating`
  - `fields_helper_formats_text_and_object_templates`
  - `fields_helper_groups_counts_uniques_and_sorts_by_selectors`
- `/home/osso/Repos/hostrun/src/eval_tool.rs`:
  - `parse_eval_arguments_accepts_code_and_optional_session`
  - `parse_eval_arguments_rejects_missing_code`
- `/home/osso/Repos/hostrun/src/mcp_server.rs`:
  - `hostrun_eval_tool_schema_requires_code`
  - `hostrun_eval_tool_schema_warns_against_common_wrong_calls`
  - `hostrun_eval_reuses_session_state`
  - `hostrun_mcp_returns_approval_requests_for_host_operations`
- `codex-rs/hostrun-adapter/src/tool_bundle.rs`:
  - `hostrun_eval_tool_spec_accepts_session_id_and_code`
  - `missing_code_returns_model_visible_error`
  - `executor_returns_quickjs_eval_json`
  - `executor_defaults_missing_session_id_to_thread_session`
  - `executor_returns_approval_request_json`
  - `executor_returns_cli_approval_request_json`
  - `executor_captures_console_messages`
- `codex-rs/hostrun-adapter/src/tool_contributor.rs`:
  - `contributor_returns_hostrun_eval_bundle`
  - `install_adds_hostrun_tool_contributor`
  - `managed_lifecycle_uses_existing_built_runner`
  - `feature_gated_install_hides_hostrun_when_disabled`
  - `feature_gated_install_contributes_tool_and_instructions_when_enabled`
- `codex-rs/core/src/tools/handlers/extension_tools.rs`:
  - `hostrun_extension_tool_emits_exec_events_with_code`
- `/home/osso/Repos/hostrun/js/src/*.test.ts` - prototype tests for persistent `ctx`, approval flow, and fake rclone workflows.
- `/home/osso/Repos/hostrun`:
  - `cargo test`
  - `cargo build --bin hostrun-mcp`
  - `cargo build --bin codex-hostrun-mcp`

## Known gaps (current cycle)

- [ ] Update contributed Hostrun instructions to use public `fs.*`, `rclone.*`, `fd.*`, `rg.*`, `http.*`, and `cli.*` APIs.
- [ ] Implement public file, temp, rclone, fd, rg, and HTTP helpers with approval-aware host execution.
- [ ] Implement the command builder API for `cli.<program>` so stdout/stderr redirects and stdin piping are real runtime behavior.
- [ ] Add tests for stdout/stderr capture, redirects, stderr/stdout composition, stdin sources, stream-handle piping, and command graph approval text.
- [ ] Add tests for HTTP query params, headers, auth redaction, JSON/form/raw/file bodies, response save-to-file, timeout/retry/redirect policy metadata, redirect disabling, non-2xx handling, and multipart metadata/execution.
- [ ] Add tests for JSON/YAML/CSV/JSONL parse/serialize helpers, including string parsing, command-output parsing, stdin serialization, file serialization, conversion helpers, and malformed parser errors.
- [ ] Add tests for collection and table helpers, including non-mutating `sorted`/`reversed`, fd/rg structured output parsing, aggregation helpers, field-template formatting, and invalid transform errors.
- [ ] Add tests for temp resource cleanup on success and failure.
- [ ] Update contributed Hostrun instructions after the command builder API is implemented, keeping instructions aligned with tested behavior.
- [ ] Add `docs/wiki/systems/hostrun.md` with architecture details once the command builder design stabilizes.

## Out of scope

- Shell compatibility. Hostrun command execution is argv/graph based and should not try to parse arbitrary shell syntax.
- Replacing direct repo-native commands such as `cargo test`, `git`, package managers, deploy scripts, or project CLIs when direct execution is clearer.
- A security sandbox for arbitrary JavaScript libraries. Hostrun host effects must go through explicit, approval-gated capabilities.
- Rebase-risk tracking. During merge planning, confirm Hostrun feature gating,
  public tool naming, session reuse, and approval-gated helper behavior with the
  tests listed above.
