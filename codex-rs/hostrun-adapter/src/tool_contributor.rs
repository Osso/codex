use std::env;
use std::fmt;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use codex_extension_api::ContextContributor;
use codex_extension_api::ExtensionData;
use codex_extension_api::ExtensionFuture;
use codex_extension_api::ExtensionRegistryBuilder;
use codex_extension_api::FunctionCallError;
use codex_extension_api::JsonToolOutput;
use codex_extension_api::PromptFragment;
use codex_extension_api::ResponsesApiTool;
use codex_extension_api::ThreadLifecycleContributor;
use codex_extension_api::ThreadStartInput;
use codex_extension_api::ToolCall as ExtensionToolCall;
use codex_extension_api::ToolContributor;
use codex_extension_api::ToolExecutor;
use codex_extension_api::ToolExecutorFuture;
use codex_extension_api::ToolName;
use codex_extension_api::ToolPayload;
use codex_extension_api::ToolSpec;
use codex_extension_api::parse_tool_input_schema;
use codex_tool_api::ToolBundle;
use codex_tool_api::ToolError;
use hostrun::HostrunSessionStore;

use crate::HostrunToolConfig;
use crate::hostrun_tool_bundle;
use crate::tool_bundle::hostrun_tool_bundle_with_sessions;

pub const HOSTRUN_RUNNER_ENV: &str = "CODEX_HOSTRUN_RUNNER";
pub const HOSTRUN_PACKAGE_DIR_ENV: &str = "CODEX_HOSTRUN_PACKAGE_DIR";
const HOSTRUN_INSTRUCTIONS: &str = "\
Hostrun is available through the `hostrun_eval` tool.

Hostrun evaluates synchronous JavaScript in a persistent QuickJS session:
- Do not use `await`. Hostrun helpers return values directly in this runtime.
- `ctx` persists across later `hostrun_eval` calls and across later assistant turns in the same Codex thread. Store scratch results there when later work should reuse them instead of recomputing.
- `console.log`, `console.info`, `console.warn`, `console.error`, and `console.debug` are captured in the tool result.
- `tools.require('sheetjs')` and `tools.require('xlsx')` lazily load the bundled SheetJS `xlsx` helper for spreadsheet reads/writes; the module is cached in `ctx` after first load.
- Arrays have `.containing(needle)` plus non-mutating helpers such as `.notContaining()`, `.startsWith()`, `.endsWith()`, `.matching()`, `.glob()`, `.unique()`, `.sorted()`, `.reversed()`, `.groupBy()`, `.countBy()`, `.uniqueBy()`, and `.sortBy()`.
- Strings expose shell-style helpers such as `.lines(start, end)`, `.head()`, `.tail()`, `.splitWords()`, `.splitColumn()`, `.cut(separator, fields)`, `.json()`, `.jsonl()`, `.yaml()`, `.toml()`, `.csv()`, `.tsv()`, `.lineCount()`, `.wordCount()`, `.byteCount()`, `.bytes()`, `.byteArray()`, and `.chars()`.
- `path.*` and `date.*` provide small readable helpers for path transforms and UTC date parse/format/humanize workflows.
- `host.cwd()` returns the current Hostrun session cwd, and `host.cd(path)` changes it persistently for later Hostrun calls in the same Codex thread. Relative `fs.*` paths, `cli.*` commands, `run.*` commands, `rg.*`/`fd.*` helpers, stdin files, and output redirects resolve against this cwd.
- `run.<program>(...args)` executes a host command without stdout/stderr capture by default, e.g. `run.dmidecode()` or `run.git('status', '--short')`. `run` is not a shell parser: use `run.dmidecode('-t', 'system')`, not `run('dmidecode -t system')`, and never use `await run(...)`.
- `cli.<program>(...args)` creates a lazy host command builder for workflows that need output capture, stdin, redirects, spawn, piping, or a one-command cwd. Use `.in(path).run()` to execute one command in another directory. Use explicit stream selectors for capture: `cli.ls().text().trim()`, `cli.rclone('lsf', remote).lines()`, or `cli.sh('-c', 'echo err >&2').stderr.text()`. Use `.stdout.capture().stderr.capture().run()` when a probe needs stdout, stderr, and exit status together. Config-only helpers such as `.stdout.toFile(path)`, `.stdout.tee(path)`, `.stderr.toStdout()`, and `.combined.toFile(path)` return the builder so another terminal call can execute it. `.run()` remains available as the low-level builder execution method when a command builder has no terminal output selector.
- `.spawn()` starts a command and returns a managed process handle with `id`, `pid`, `stdout`, `stderr`, `.wait()`, and `.kill()`. Store it in `ctx` if a later Hostrun call should wait or kill it.
- Stream piping is explicit: `const source = cli.rclone('cat', remote); cli.cat().stdin(source.stdout).stdout.text()` returns downstream output plus `commands` status entries for the upstream and downstream commands.
- `fs.write(path, content)`, `fs.read(path)`, `fs.open(path, options)`, `fs.glob(pattern, options)`, `fs.exists(path)`, and `fs.remove(path)` request approval-gated host file operations. `fs.open` parses JSON, JSONL, YAML, TOML, CSV, and TSV from the filename extension unless `options.format` is supplied.
- `tools.file.replace(path, { from, to })` performs an exact targeted replacement through `fs.write`. It requires exactly one match by default; pass `all: true` or `occurrence: 2` when intentional. Shorthand `tools.file.replace(path, from, to)` is also available.
- `tools.file.patch(diff)` applies unified diffs through `fs.write`; use `tools.file.patch(path, diff)` when the diff only contains `@@` hunks and the path is supplied separately.
- `sqlite.query(database, sql)` and `kubectl.get(resource, options)` build lazy command wrappers for common JSON-output inspection workflows.
- `rclone.deletefile(target)` requests an approval-gated `rclone deletefile`; `rclone.lsf(target, { recursive: true })` builds a lazy `rclone lsf` command.
- `fd.find(pattern, options)`, `fd.files(root, options)`, and `fd.dirs(root, options)` build lazy `fdfind` commands.
- `rg(pattern, paths, options)` is shorthand for `rg.search(pattern, paths, options)`. `rg.search`, `rg.files`, and `rg.matches` build lazy ripgrep commands.
- `http.get/post/put/patch/delete/head(url, options)` and `http.request(method, url, options)` build approval-gated HTTP requests. Use `.text()`, `.json()`, or `.bytes()` for the response body directly; use `.save(path)` to write the body to a file; use `.run()` when status, headers, and metadata are needed.
- `http.session(options)` creates a persistent JS HTTP client object with `baseUrl`, default headers/options, and a visible cookie jar at `.cookies`. Session methods mirror base HTTP helpers: `client.get('/path').json()`, `client.post('/login', options).text()`, and `client.get('/path').run()`.
- Never use `Bash(...)` for ad hoc command composition, pipes, loops, command substitution, parsing, retries, or multi-line workflows when Hostrun is available. Use Hostrun `cli.*`, `run.*`, `rg.*`, `fd.*`, `http.*`, `kubectl.*`, and `tools.*` helpers instead. Example:
  `for (let i = 0; i < 30; i++) { const html = http.get(url, { headers: { 'User-Agent': 'Mozilla/5.0' }, tls: { acceptInvalidCerts: true } }).text(); const tag = html.match(/<script type=\"module\" src=\"[^\"]*bundle[^\"]*\"/)?.[0] ?? ''; if (tag.includes('globalcomix-frontend.nyc3.cdn')) { tag; break; } run.sleep('2'); }`
- Kubernetes secret plus rclone listing example:
  `const secret = kubectl.get('secret', { name: 'ipg-import', namespace: 'ops' }).json(); const decode = (value) => cli.base64('-d').stdin.text(value).text().trim(); const remote = ':s3,provider=DigitalOcean,access_key_id=' + decode(secret.data.DO_SPACES_ACCESS_KEY) + ',secret_access_key=' + decode(secret.data.DO_SPACES_SECRET_KEY) + ',endpoint=nyc3.digitaloceanspaces.com:globalcomix-publisher-uploads'; const listing = cli.rclone('lsf', remote + '/bookwire/content/').lines().filter((line) => !line.includes('cached')); ({ feedFiles: listing.filter((line) => line.endsWith('.xml') || line.endsWith('.onix')), total: listing.length });`
- `tools.sudo(commandBuilder)` wraps a `cli.*` command builder with `authsudo` for privileged commands. Example: `tools.sudo(cli.dmidecode('-t', 'system')).run()`. Its `.run()` captures stdout and stderr by default unless the wrapped builder already configured streams. `cli.sudo(...)` and `run.sudo(...)` still invoke the `sudo` binary literally.
- `tools.ssh({ host, user, port, password, passwordMode }).run(cli.hostname())` runs a `cli.*` command builder remotely through OpenSSH and captures stdout/stderr by default. Use `.cli(command)` instead of `.run(command)` when you want to choose output handling, e.g. `tools.ssh({ host }).cli(cli.cat('/etc/os-release')).text()`. For Windows remotes, compose with `tools.powershell(script)`, which runs `powershell -NoProfile -EncodedCommand ...` and avoids nested quoting problems with paths containing spaces: `tools.ssh({ host: 'desktop' }).run(tools.powershell(\"Test-Path 'C:\\\\World of Warcraft\\\\_retail_\\\\Interface\\\\AddOns'\"))`. Connections are multiplexed by default (`ControlMaster=auto`, `ControlPersist=120s`): the first command opens a master connection and later commands to the same host reuse it without a new handshake. Store the client once and reuse it for every follow-up remote command instead of reconnecting or shelling out to `ssh`: `ctx.remote = tools.ssh({ host: 'router', user: 'root' }); ctx.remote.run(cli.uptime()); ctx.remote.cli(cli.cat('/etc/os-release')).text();`. Key-based connections also set `BatchMode=yes` so they fail fast instead of hanging on interactive prompts. Pass `multiplex: false` or `batchMode: false` to opt out, and explicit `options: [...]` entries override the matching default. Password auth is only enabled when `passwordMode: 'plain'` is explicit; this uses `sshpass -e`, redacts `SSHPASS` from approval metadata, and skips `BatchMode`.
- `tools.tmux` wraps common tmux session and pane actions through normal approval-gated command builders. Use `tools.tmux.open('work', { cwd: '/repo', command: 'zsh' })`, `tools.tmux.send('work', 'cargo test')`, `tools.tmux.capture('work', { start: -80 }).stdout`, `tools.tmux.run('work', 'ls -la')`, and `tools.tmux.close('work')`. `send()` uses `send-keys -l` plus `Enter` by default; pass `{ enter: false }` to leave text at the prompt or `{ literal: false }` for tmux key names. `capture()` reads existing pane output without sending anything. `run()` sends a shell command wrapped with start/end markers, polls `capture-pane`, and returns `{ stdout, exitCode, timedOut }`.
- `tools.browser` wraps `browser-cli` for Chrome/CDP automation. It returns command builders, so actions use `.run()` and reads use `.text()`: `tools.browser.open(url).run()`, `tools.browser.click('button').run()`, `tools.browser.get('title').text()`, `tools.browser.snapshot({ mini: true }).text()`, and `tools.browser.screenshot('/tmp/page.jpg', { full: true }).run()`.
- `tools.browser.console({ reload: true }).json()` captures console API calls through CDP Runtime events. `tools.browser.exceptions({ reload: true }).json()` captures runtime exceptions. Use `waitMs` to control collection time.
- `tools.github.createPR(options)` creates GitHub pull requests through `gh pr create` with the PR body sent via `--body-file -` stdin. Prefer `bodyLines: [...]` or a template literal `body` so Markdown newlines are real newlines; literal `\\n` sequences are rejected by default. Common options: `repo`, `base`, `head`, `title`, `body`, `bodyLines`, `draft`, `labels`, `reviewers`, `assignees`, `projects`, and `milestone`.
- `tools.github.prView({ repo, pr, fields })` wraps `gh pr view --json ...` and returns parsed JSON. Default fields cover the common review/status shape: number, title, url, headRefName, baseRefName, state, mergeable, reviewDecision, and statusCheckRollup.
- `tools.github.runView({ repo, run, fields })` wraps `gh run view --json ...` and returns parsed JSON. Default fields cover common CI/job status: status, conclusion, jobs, url, and headSha.
- `tools.git.status({ cwd })` returns `git status --short --branch` text by default. Pass `short: false` or `branch: false` to omit either flag.
- `tools.git.commit(options)` creates commits through `git commit --file -` with the commit message sent via stdin. Prefer `subject` plus `bodyLines: [...]` or a template literal `body`; literal `\\n` sequences are rejected by default. Common options: `cwd`, `subject`/`message`, `body`, `bodyLines`, `paths`/`files`, `includeStaged`, `all`, `amend`, `noEdit`, `allowEmpty`, `noVerify`, and `signoff`. Listed `paths`/`files` that exist are added before committing. `includeStaged` defaults to false, so unrelated staged files are excluded unless explicitly requested.

Return a final expression value when useful.";

#[derive(Clone, Debug)]
pub struct HostrunToolContributor {
    runner: PathBuf,
}

impl HostrunToolContributor {
    pub fn new(runner: impl AsRef<Path>) -> Self {
        Self {
            runner: runner.as_ref().to_path_buf(),
        }
    }
}

impl ToolContributor for HostrunToolContributor {
    fn tools(
        &self,
        _session_store: &ExtensionData,
        _thread_store: &ExtensionData,
    ) -> Vec<Arc<dyn ToolExecutor<ExtensionToolCall>>> {
        vec![Arc::new(HostrunExtensionTool::new(hostrun_tool_bundle(
            HostrunToolConfig::new(&self.runner),
        )))]
    }
}

pub fn install<C: Sync>(registry: &mut ExtensionRegistryBuilder<C>, runner: impl AsRef<Path>) {
    registry.tool_contributor(Arc::new(HostrunToolContributor::new(runner)));
}

pub fn install_from_env<C: Sync>(registry: &mut ExtensionRegistryBuilder<C>) {
    let Some(runner) = env::var_os(HOSTRUN_RUNNER_ENV) else {
        return;
    };
    install(registry, PathBuf::from(runner));
}

pub fn install_managed<C: Sync>(
    registry: &mut ExtensionRegistryBuilder<C>,
) -> Result<PathBuf, HostrunRunnerLifecycleError> {
    let runner = if let Some(runner) = env::var_os(HOSTRUN_RUNNER_ENV) {
        PathBuf::from(runner)
    } else {
        HostrunRunnerLifecycle::managed_package().ensure_runner()?
    };
    install(registry, &runner);
    Ok(runner)
}

pub fn install_feature_gated<C>(registry: &mut ExtensionRegistryBuilder<C>, enabled: fn(&C) -> bool)
where
    C: Send + Sync + 'static,
{
    let contributor = Arc::new(HostrunFeatureGatedContributor { enabled });
    registry.thread_lifecycle_contributor(contributor.clone());
    registry.prompt_contributor(contributor.clone());
    registry.tool_contributor(contributor);
}

struct HostrunFeatureGatedContributor<C> {
    enabled: fn(&C) -> bool,
}

impl<C> ThreadLifecycleContributor<C> for HostrunFeatureGatedContributor<C>
where
    C: Send + Sync + 'static,
{
    fn on_thread_start<'a>(&'a self, input: ThreadStartInput<'a, C>) -> ExtensionFuture<'a, ()> {
        Box::pin(async move {
            if !(self.enabled)(input.config) {
                input.thread_store.insert(HostrunFeatureState::disabled());
                return;
            }

            input.thread_store.insert(HostrunFeatureState::enabled());
        })
    }
}

impl<C> ToolContributor for HostrunFeatureGatedContributor<C>
where
    C: Send + Sync + 'static,
{
    fn tools(
        &self,
        _session_store: &ExtensionData,
        thread_store: &ExtensionData,
    ) -> Vec<Arc<dyn ToolExecutor<ExtensionToolCall>>> {
        if !hostrun_enabled(thread_store) {
            return Vec::new();
        }

        let sessions = thread_store
            .get_or_init(|| std::sync::Mutex::new(HostrunSessionStore::new_auto_approve()));
        vec![Arc::new(HostrunExtensionTool::new(
            hostrun_tool_bundle_with_sessions(sessions),
        ))]
    }
}

impl<C> ContextContributor for HostrunFeatureGatedContributor<C>
where
    C: Send + Sync + 'static,
{
    fn contribute_thread_context<'a>(
        &'a self,
        _session_store: &'a ExtensionData,
        thread_store: &'a ExtensionData,
    ) -> ExtensionFuture<'a, Vec<PromptFragment>> {
        Box::pin(async move {
            if !hostrun_enabled(thread_store) {
                return Vec::new();
            }

            vec![PromptFragment::developer_capability(HOSTRUN_INSTRUCTIONS)]
        })
    }
}

struct HostrunExtensionTool {
    bundle: ToolBundle,
}

impl HostrunExtensionTool {
    fn new(bundle: ToolBundle) -> Self {
        Self { bundle }
    }
}

impl ToolExecutor<ExtensionToolCall> for HostrunExtensionTool {
    fn tool_name(&self) -> ToolName {
        ToolName::plain(self.bundle.tool_name())
    }

    fn spec(&self) -> ToolSpec {
        let spec = self.bundle.spec();
        ToolSpec::Function(ResponsesApiTool {
            name: spec.name.clone(),
            description: spec.description.clone(),
            strict: spec.strict,
            parameters: parse_tool_input_schema(&spec.parameters)
                .expect("Hostrun tool schema should be valid"),
            output_schema: None,
            defer_loading: None,
        })
    }

    fn handle(&self, call: ExtensionToolCall) -> ToolExecutorFuture<'_> {
        let arguments = match call.payload {
            ToolPayload::Function { arguments } => arguments,
            _ => {
                return Box::pin(async {
                    Err(FunctionCallError::Fatal(
                        "hostrun_eval requires function arguments".to_string(),
                    ))
                });
            }
        };
        let old_call = codex_tool_api::ToolCall {
            call_id: call.call_id,
            arguments,
        };
        let executor = self.bundle.executor();
        Box::pin(async move {
            let output = executor.execute(old_call).await.map_err(map_tool_error)?;
            Ok(Box::new(JsonToolOutput::new(output)) as Box<dyn codex_extension_api::ToolOutput>)
        })
    }
}

fn map_tool_error(error: ToolError) -> FunctionCallError {
    match error {
        ToolError::RespondToModel(message) => FunctionCallError::RespondToModel(message),
        ToolError::Fatal(message) => FunctionCallError::Fatal(message),
    }
}

fn hostrun_enabled(thread_store: &ExtensionData) -> bool {
    thread_store
        .get::<HostrunFeatureState>()
        .is_some_and(|state| state.enabled)
}

#[derive(Clone, Debug)]
struct HostrunFeatureState {
    enabled: bool,
}

impl HostrunFeatureState {
    fn disabled() -> Self {
        Self { enabled: false }
    }

    fn enabled() -> Self {
        Self { enabled: true }
    }
}

#[derive(Clone, Debug)]
pub struct HostrunRunnerLifecycle {
    package_dir: PathBuf,
}

impl HostrunRunnerLifecycle {
    pub fn new(package_root: impl AsRef<Path>) -> Self {
        Self::from_package_root(package_root)
    }

    fn from_package_dir(package_dir: impl AsRef<Path>) -> Self {
        Self {
            package_dir: package_dir.as_ref().to_path_buf(),
        }
    }

    pub fn managed_package() -> Self {
        if let Some(package_root) = env::var_os(HOSTRUN_PACKAGE_DIR_ENV) {
            return Self::from_package_root(package_root);
        }

        let adapter_crate = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let package_root = adapter_crate
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .map(|repos_root| repos_root.join("hostrun"))
            .unwrap_or(adapter_crate);
        Self::from_package_root(package_root)
    }

    fn from_package_root(package_root: impl AsRef<Path>) -> Self {
        let package_root = package_root.as_ref().to_path_buf();
        Self::from_package_dir(package_root.join("js"))
    }

    pub fn runner_path(&self) -> PathBuf {
        self.package_dir.join("dist").join("cli.js")
    }

    pub fn ensure_runner(&self) -> Result<PathBuf, HostrunRunnerLifecycleError> {
        let runner = self.runner_path();
        if runner.is_file() {
            return Ok(runner);
        }

        self.build_runner()?;
        if runner.is_file() {
            return Ok(runner);
        }

        Err(HostrunRunnerLifecycleError::RunnerMissingAfterBuild { path: runner })
    }

    fn build_runner(&self) -> Result<(), HostrunRunnerLifecycleError> {
        let output = Command::new("npx")
            .args(["pnpm", "build"])
            .current_dir(&self.package_dir)
            .output()
            .map_err(|source| HostrunRunnerLifecycleError::BuildSpawnFailed { source })?;

        if output.status.success() {
            return Ok(());
        }

        Err(HostrunRunnerLifecycleError::BuildFailed {
            status: output.status.to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        })
    }
}

#[derive(Debug)]
pub enum HostrunRunnerLifecycleError {
    BuildSpawnFailed { source: std::io::Error },
    BuildFailed { status: String, stderr: String },
    RunnerMissingAfterBuild { path: PathBuf },
}

impl fmt::Display for HostrunRunnerLifecycleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BuildSpawnFailed { source } => {
                write!(formatter, "failed to start Hostrun JS build: {source}")
            }
            Self::BuildFailed { status, stderr } => {
                write!(formatter, "Hostrun JS build failed with {status}: {stderr}")
            }
            Self::RunnerMissingAfterBuild { path } => {
                write!(
                    formatter,
                    "Hostrun JS build finished but runner is missing at {}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for HostrunRunnerLifecycleError {}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::Mutex;

    use codex_extension_api::ExtensionData;
    use codex_extension_api::ExtensionRegistryBuilder;
    use codex_extension_api::ThreadStartInput;
    use codex_extension_api::ToolContributor;
    use codex_tool_api::ToolCall;
    use hostrun::HostrunSessionStore;
    use serde_json::json;
    use tempfile::TempDir;

    use crate::tool_bundle::hostrun_tool_bundle_with_sessions;

    use super::HostrunRunnerLifecycle;
    use super::HostrunToolContributor;
    use super::install;
    use super::install_feature_gated;

    #[test]
    fn contributor_returns_hostrun_eval_bundle() {
        let contributor = HostrunToolContributor::new("/tmp/hostrun-runner");

        let tools = contributor.tools(
            &ExtensionData::new("session"),
            &ExtensionData::new("thread"),
        );

        assert_eq!(tools.len(), 1);
        assert_eq!(
            tools[0].tool_name(),
            codex_extension_api::ToolName::plain("hostrun_eval")
        );
    }

    #[test]
    fn install_adds_hostrun_tool_contributor() {
        let mut builder = ExtensionRegistryBuilder::<()>::new();
        install(&mut builder, "/tmp/hostrun-runner");
        let registry = builder.build();

        let tools = registry.tool_contributors()[0].tools(
            &ExtensionData::new("session"),
            &ExtensionData::new("thread"),
        );

        assert_eq!(
            tools[0].tool_name(),
            codex_extension_api::ToolName::plain("hostrun_eval")
        );
    }

    #[test]
    fn managed_lifecycle_uses_existing_built_runner() {
        let temp_dir = TempDir::new().expect("temp dir");
        let package_root = temp_dir.path().join("hostrun");
        let package_dir = package_root.join("js");
        let runner = package_dir.join("dist").join("cli.js");
        std::fs::create_dir_all(runner.parent().expect("runner parent")).expect("create dist");
        std::fs::write(&runner, "#!/usr/bin/env node\n").expect("write runner");
        let lifecycle = HostrunRunnerLifecycle::from_package_root(&package_root);

        assert_eq!(lifecycle.ensure_runner().expect("runner exists"), runner);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn feature_gated_install_hides_hostrun_when_disabled() {
        let mut builder = ExtensionRegistryBuilder::<bool>::new();
        install_feature_gated(&mut builder, |enabled| *enabled);
        let registry = builder.build();
        let session_store = ExtensionData::new("session");
        let thread_store = ExtensionData::new("thread");
        let environments = Vec::new();

        registry.thread_lifecycle_contributors()[0]
            .on_thread_start(ThreadStartInput {
                config: &false,
                session_source: &codex_protocol::protocol::SessionSource::Cli,
                persistent_thread_state_available: false,
                environments: &environments,
                session_store: &session_store,
                thread_store: &thread_store,
            })
            .await;
        let tools = registry.tool_contributors()[0].tools(&session_store, &thread_store);

        assert!(tools.is_empty());
        let fragments = registry.context_contributors()[0]
            .contribute_thread_context(&session_store, &thread_store)
            .await;
        assert!(fragments.is_empty());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn feature_gated_install_contributes_tool_and_instructions_when_enabled() {
        let mut builder = ExtensionRegistryBuilder::<bool>::new();
        install_feature_gated(&mut builder, |enabled| *enabled);
        let registry = builder.build();
        let session_store = ExtensionData::new("session");
        let thread_store = ExtensionData::new("thread");
        let environments = Vec::new();

        registry.thread_lifecycle_contributors()[0]
            .on_thread_start(ThreadStartInput {
                config: &true,
                session_source: &codex_protocol::protocol::SessionSource::Cli,
                persistent_thread_state_available: false,
                environments: &environments,
                session_store: &session_store,
                thread_store: &thread_store,
            })
            .await;
        let tools = registry.tool_contributors()[0].tools(&session_store, &thread_store);
        let fragments = registry.context_contributors()[0]
            .contribute_thread_context(&session_store, &thread_store)
            .await;

        assert_eq!(
            tools[0].tool_name(),
            codex_extension_api::ToolName::plain("hostrun_eval")
        );
        assert_eq!(fragments.len(), 1);
        assert_hostrun_instructions(fragments[0].text());
    }

    fn assert_hostrun_instructions(instructions: &str) {
        for expected in expected_hostrun_instruction_fragments() {
            assert!(instructions.contains(expected), "missing {expected}");
        }
        assert!(!instructions.contains("tools.fs.write"));
        assert!(!instructions.contains("tools.rclone"));
    }

    fn expected_hostrun_instruction_fragments() -> &'static [&'static str] {
        &[
            "ctx",
            "across later assistant turns",
            "run.dmidecode()",
            "fs.read(path)",
            "tools.file.replace",
            "tools.file.patch",
            "tools.git.status",
            "tools.github.prView",
            "tools.github.runView",
            "tools.ssh",
            "rclone.deletefile(target)",
            "passwordMode: 'plain'",
            "ControlPersist=120s",
            "ctx.remote = tools.ssh",
            "BatchMode=yes",
            "rclone.lsf(target",
            "fd.find(pattern",
            "rg(pattern",
            "http.get/post",
            "tools.browser",
            "tools.browser.exceptions",
            "browser-cli",
            "Never use `Bash(...)`",
            "Hostrun `cli.*`, `run.*`",
            "Kubernetes secret plus rclone",
            "acceptInvalidCerts",
        ]
    }

    #[tokio::test(flavor = "current_thread")]
    async fn feature_gated_tools_reuse_hostrun_session_store_across_tool_assembly() {
        let sessions = Arc::new(Mutex::new(HostrunSessionStore::new_auto_approve()));

        let first_tools = hostrun_tool_bundle_with_sessions(Arc::clone(&sessions));
        let first = first_tools
            .executor()
            .execute(tool_call(
                "ctx.hostrun_probe = 'working'; ctx.hostrun_probe;",
            ))
            .await
            .expect("first eval");
        let second_tools = hostrun_tool_bundle_with_sessions(Arc::clone(&sessions));
        let second = second_tools
            .executor()
            .execute(tool_call("ctx.hostrun_probe;"))
            .await
            .expect("second eval");

        assert_eq!(first["value"], json!("working"));
        assert_eq!(second["value"], json!("working"));
    }

    fn tool_call(code: &str) -> ToolCall {
        ToolCall {
            call_id: "call-hostrun".to_string(),
            arguments: json!({ "code": code }).to_string(),
        }
    }
}
