use pretty_assertions::assert_eq;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use toml::Value;

const FORK_PARENT: &str = "1a74b0cc7f";
const REMOVED_UPSTREAM_PATHS: &[&str] = &[
    "MODULE.bazel",
    "MODULE.bazel.lock",
    ".bazelrc",
    ".bazelversion",
    "BUILD.bazel",
    "defs.bzl",
    "rbe.bzl",
    "workspace_root_test_launcher.bat.tpl",
    "workspace_root_test_launcher.sh.tpl",
    "patches",
    "third_party/v8",
    ".github/workflows/bazel.yml",
    ".github/workflows/rusty-v8-release.yml",
    ".github/workflows/v8-canary.yml",
    ".github/workflows/Dockerfile.bazel",
    ".github/actions/setup-bazel-ci",
    ".github/actions/setup-rusty-v8-musl",
    ".github/actions/prepare-bazel-ci",
    ".github/workflows/sdk.yml",
    "sdk/typescript",
    "argument-comment-lint",
    "codex-rs/argument-comment-lint",
    "shell-tool-mcp",
    "codex-rs/shell-tool-mcp",
    "codex-rs/responses-api-proxy",
    "codex-rs/cloud-tasks",
    "codex-rs/cloud-tasks-client",
    "codex-rs/cloud-tasks-mock-client",
    "codex-rs/realtime-webrtc",
    "codex-rs/windows-sandbox-rs",
    "codex-rs/core/src/windows_sandbox.rs",
    "codex-rs/core/src/windows_sandbox",
    "codex-rs/tui/src/chatwidget/connectors.rs",
    "codex-rs/lmstudio",
    "codex-rs/mcp-server",
    "codex-rs/cloud-requirements",
    "codex-rs/aws-auth",
    "codex-rs/bedrock",
];
const REMOVED_CRATE_DEPENDENCY_NAMES: &[&str] = &[
    "argument-comment-lint",
    "shell-tool-mcp",
    "codex-responses-api-proxy",
    "codex-cloud-tasks",
    "codex-cloud-tasks-client",
    "codex-cloud-tasks-mock-client",
    "codex-realtime-webrtc",
    "windows-sandbox-rs",
    "codex-lmstudio",
    "codex-mcp-server",
    "codex-cloud-requirements",
    "codex-aws-auth",
    "codex-bedrock",
    "codex-rollout-trace",
];

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("core crate should live inside workspace")
        .to_path_buf()
}

fn repo_root() -> PathBuf {
    workspace_root()
        .parent()
        .expect("workspace should live inside repository")
        .to_path_buf()
}

fn collect_files(root: &Path, files: &mut Vec<PathBuf>) {
    if !root.exists() {
        return;
    }
    let entries = std::fs::read_dir(root)
        .unwrap_or_else(|err| panic!("failed to read directory {}: {err}", root.display()));
    for entry in entries {
        let path = entry
            .unwrap_or_else(|err| panic!("failed to read entry in {}: {err}", root.display()))
            .path();
        if path
            .file_name()
            .is_some_and(|name| name == "target" || name == "node_modules")
        {
            continue;
        }
        if path.is_dir() {
            collect_files(&path, files);
        } else {
            files.push(path);
        }
    }
}

fn read_to_string(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()))
}

fn backtick_spans(text: &str) -> Vec<&str> {
    let mut spans = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('`') {
        let after_start = &rest[start + 1..];
        let Some(end) = after_start.find('`') else {
            break;
        };
        spans.push(&after_start[..end]);
        rest = &after_start[end + 1..];
    }
    spans
}

fn actionable_spec_path(root: &Path, spec_path: &str, code_span: &str) -> Option<PathBuf> {
    if code_span.starts_with("docs/wiki/systems/") {
        return None;
    }
    if spec_path == "docs/specs/upstream-removals.md"
        && (code_span.contains("windows_sandbox") || code_span.contains("connectors.rs"))
    {
        return None;
    }
    let has_file_extension = [
        ".rs", ".snap", ".json", ".toml", ".md", ".sh", ".ts", ".tsx", ".js", ".py",
    ]
    .iter()
    .any(|extension| code_span.ends_with(extension));
    if !has_file_extension {
        return None;
    }
    if code_span.starts_with('/') {
        return Some(PathBuf::from(code_span));
    }
    let repo_relative_prefixes = [
        "codex-rs/",
        "docs/",
        ".github/",
        "sdk/",
        "third_party/",
        "shell-tool-mcp",
        "argument-comment-lint",
    ];
    repo_relative_prefixes
        .iter()
        .any(|prefix| code_span.starts_with(prefix))
        .then(|| root.join(code_span))
}

fn markdown_section<'a>(text: &'a str, heading: &str) -> &'a str {
    let section_heading = format!("## {heading}");
    let Some(start) = text.find(&section_heading) else {
        return "";
    };
    let section = &text[start + section_heading.len()..];
    section.find("\n## ").map_or(section, |end| &section[..end])
}

fn checked_spec_item_has_inline_evidence(line: &str) -> bool {
    if !line.starts_with("- [x]") {
        return true;
    }
    !backtick_spans(line).is_empty()
        || line.split('(').skip(1).any(|suffix| {
            suffix
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_alphanumeric())
        })
}

fn has_test_marker(path: &Path) -> bool {
    if path.extension().and_then(|ext| ext.to_str()) == Some("snap") {
        return true;
    }
    let text = read_to_string(path);
    text.contains("#[test]")
        || text.contains("#[tokio::test")
        || text.contains("insta::assert")
        || text.contains("assert_snapshot!")
}

fn is_snake_case_reference(code_span: &str) -> bool {
    code_span.contains('_')
        && code_span
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
        && code_span
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_lowercase())
}

fn snake_case_tokens(text: &str) -> BTreeSet<String> {
    text.split(|ch: char| !(ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_'))
        .filter(|token| is_snake_case_reference(token))
        .map(str::to_string)
        .collect()
}

fn read_toml(path: &Path) -> Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    toml::from_str(&text).unwrap_or_else(|err| panic!("failed to parse {}: {err}", path.display()))
}

fn assert_paths_absent(root: &Path, paths: &[&str]) {
    let present_paths = paths
        .iter()
        .filter(|path| root.join(path).exists())
        .copied()
        .collect::<Vec<_>>();
    assert_eq!(present_paths, Vec::<&str>::new());
}

#[test]
fn removed_upstream_crates_and_tools_stay_absent() {
    assert_paths_absent(&repo_root(), REMOVED_UPSTREAM_PATHS);
}

#[test]
fn removed_path_list_matches_fork_parent_tree_state() {
    let root = repo_root();
    assert!(
        git_treeish_exists(&root, FORK_PARENT),
        "fork parent {FORK_PARENT} must exist for upstream-removal validation"
    );
    let present_in_fork_parent = REMOVED_UPSTREAM_PATHS
        .iter()
        .filter(|path| git_tree_has_path(&root, FORK_PARENT, path))
        .copied()
        .collect::<Vec<_>>();

    assert_eq!(present_in_fork_parent, Vec::<&str>::new());
}

#[test]
fn removed_crate_dependencies_stay_absent_from_manifests() {
    let present_dependencies = cargo_manifests(&workspace_root())
        .into_iter()
        .flat_map(|manifest_path| {
            let manifest = read_toml(&manifest_path);
            REMOVED_CRATE_DEPENDENCY_NAMES
                .iter()
                .filter(move |dependency_name| manifest_uses_dependency(&manifest, dependency_name))
                .map(move |dependency_name| {
                    format!("{}:{dependency_name}", manifest_path.display())
                })
        })
        .collect::<Vec<_>>();

    assert_eq!(present_dependencies, Vec::<String>::new());
}

#[test]
fn argument_comment_lint_ci_wiring_stays_removed() {
    let mut workflow_paths = Vec::new();
    collect_files(&repo_root().join(".github/workflows"), &mut workflow_paths);
    workflow_paths.retain(|path| {
        matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("yml" | "yaml")
        )
    });

    let stale_references = workflow_paths
        .iter()
        .filter_map(|path| {
            let workflow = read_to_string(path);
            workflow
                .contains("argument-comment-lint")
                .then(|| path.display().to_string())
        })
        .collect::<Vec<_>>();

    assert_eq!(stale_references, Vec::<String>::new());
}

#[test]
fn removed_paths_have_rebase_decisions_in_spec() {
    let spec = std::fs::read_to_string(repo_root().join("docs/specs/upstream-removals.md"))
        .expect("upstream-removals spec");
    let unclassified_paths = REMOVED_UPSTREAM_PATHS
        .iter()
        .filter(|path| !spec.contains(&format!("- `{path}` — remove:")))
        .copied()
        .collect::<Vec<_>>();

    assert_eq!(unclassified_paths, Vec::<&str>::new());
}

#[test]
fn docs_specs_reference_live_test_evidence() {
    let root = repo_root();
    let specs_dir = root.join("docs/specs");
    let mut spec_paths = Vec::new();
    collect_files(&specs_dir, &mut spec_paths);
    spec_paths.retain(|path| path.extension().is_some_and(|ext| ext == "md"));
    spec_paths.sort();

    let mut source_paths = Vec::new();
    collect_files(&root.join("codex-rs"), &mut source_paths);
    collect_files(Path::new("/home/osso/Repos/hostrun/src"), &mut source_paths);
    let claude_bash_hook_access_mode_tests =
        Path::new("/syncthing/Sync/Projects/claude/claude-bash-hook/src/access_mode_tests.rs");
    if claude_bash_hook_access_mode_tests.exists() {
        source_paths.push(claude_bash_hook_access_mode_tests.to_path_buf());
    }
    let hostrun_readme = Path::new("/home/osso/Repos/hostrun/README.md");
    if hostrun_readme.exists() {
        source_paths.push(hostrun_readme.to_path_buf());
    }

    let source_snake_case_refs = source_paths
        .iter()
        .filter(|path| {
            matches!(
                path.extension().and_then(|ext| ext.to_str()),
                Some("rs" | "md" | "snap" | "toml" | "json")
            )
        })
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .flat_map(|text| snake_case_tokens(&text))
        .collect::<BTreeSet<_>>();

    let ignored_snake_case_refs = BTreeSet::from([
        "agent_id",
        "approval_policy",
        "call_id",
        "code_color",
        "descendant_agent_statuses",
        "exec_command",
        "file_path",
        "fork_history",
        "fork_turns",
        "hostrun_eval",
        "list_running_agents",
        "local_shell",
        "mcp__server__tool",
        "permission_decision",
        "shell_command",
        "strong_color",
        "task_name",
        "thread_id",
        "tool_name",
        "turn_id",
        "updated_input",
        "verify_agent",
        "write_stdin",
    ]);
    let stale_phrases = [
        "remain unverified",
        "no named test",
        "not yet shipped",
        "needs test",
        "needs coverage",
        "currently a `.snap.new`",
    ];

    let mut failures = Vec::new();
    for spec_path in spec_paths {
        let relative_spec_path = spec_path
            .strip_prefix(&root)
            .expect("spec path should be under repo root")
            .display()
            .to_string();
        let spec = read_to_string(&spec_path);
        let tests_section = markdown_section(&spec, "Tests asserting this spec");
        if tests_section.is_empty() {
            failures.push(format!(
                "{relative_spec_path}: missing `Tests asserting this spec` section"
            ));
        }

        if spec.lines().any(|line| line.starts_with("- [ ]")) {
            failures.push(format!(
                "{relative_spec_path}: contains unchecked spec items"
            ));
        }
        for (line_number, line) in markdown_section(&spec, "What it must do")
            .lines()
            .enumerate()
        {
            if !checked_spec_item_has_inline_evidence(line) {
                failures.push(format!(
                    "{}:{}: checked spec item lacks same-line test evidence",
                    relative_spec_path,
                    line_number + 1
                ));
            }
        }
        for phrase in stale_phrases {
            if spec.find(phrase).is_some() {
                failures.push(format!(
                    "{relative_spec_path}: contains stale validation phrase `{phrase}`"
                ));
            }
        }

        for code_span in backtick_spans(&spec) {
            if let Some(path) = actionable_spec_path(&root, &relative_spec_path, code_span)
                && !path.exists()
            {
                failures.push(format!(
                    "{relative_spec_path}: referenced file does not exist: {code_span}"
                ));
            }
        }

        for code_span in backtick_spans(tests_section) {
            if let Some(path) = actionable_spec_path(&root, &relative_spec_path, code_span)
                && path.exists()
                && !has_test_marker(&path)
            {
                failures.push(format!(
                    "{relative_spec_path}: test evidence path has no test marker: {code_span}"
                ));
            }
        }

        for code_span in backtick_spans(&spec) {
            if is_snake_case_reference(code_span)
                && ignored_snake_case_refs.get(code_span).is_none()
                && source_snake_case_refs.get(code_span).is_none()
            {
                failures.push(format!(
                    "{relative_spec_path}: referenced evidence name not found in source: {code_span}"
                ));
            }
        }
    }

    assert_eq!(failures, Vec::<String>::new());
}

#[test]
fn workspace_default_member_and_dev_profile_stay_fork_tuned() {
    let cargo = read_toml(&workspace_root().join("Cargo.toml"));
    assert_eq!(
        cargo["workspace"]["default-members"].as_array(),
        Some(&vec![Value::String("cli".to_string())])
    );
    assert_eq!(
        cargo["profile"]["dev"]["debug"].as_str(),
        Some("line-tables-only")
    );
    assert_eq!(
        cargo["profile"]["dev"]["split-debuginfo"].as_str(),
        Some("unpacked")
    );
}

#[test]
fn local_cargo_config_keeps_linux_fast_linker_settings() {
    let config = read_toml(&workspace_root().join(".cargo/config.toml"));
    let rustflags = config["target"]["x86_64-unknown-linux-gnu"]["rustflags"]
        .as_array()
        .expect("linux target rustflags should be present")
        .iter()
        .map(|value| value.as_str().expect("rustflag should be a string"))
        .collect::<Vec<_>>();
    assert!(rustflags.contains(&"target-cpu=native"));
    assert!(rustflags.contains(&"link-arg=-fuse-ld=mold"));
    assert!(rustflags.contains(&"share-generics=y"));
    assert!(
        repo_root()
            .join("docs/gpt-5.4-underperformance-fix.md")
            .exists()
    );
}

#[test]
fn feedback_and_analytics_stay_noop_compatibility_surfaces() {
    let analytics_cargo = read_toml(&workspace_root().join("analytics/Cargo.toml"));
    let feedback_cargo = read_toml(&workspace_root().join("feedback/Cargo.toml"));
    assert_no_workspace_dependencies(
        &analytics_cargo,
        &["reqwest", "tokio", "tokio-util", "eventsource-stream"],
    );
    assert_no_workspace_dependencies(
        &feedback_cargo,
        &["reqwest", "tokio", "tokio-util", "eventsource-stream"],
    );

    assert_eq!(
        std::mem::size_of::<codex_analytics::AnalyticsEventsClient>(),
        0
    );

    let feedback = codex_feedback::CodexFeedback::new();
    let snapshot = feedback.snapshot(/*conversation_id*/ None);
    assert_eq!(snapshot.thread_id, "");
    let tags = BTreeMap::from([("source".to_string(), "test".to_string())]);
    let options = codex_feedback::FeedbackUploadOptions {
        classification: "test",
        reason: Some("no-op guard"),
        tags: Some(&tags),
        include_logs: true,
        extra_attachment_paths: &[],
        session_source: None,
        logs_override: Some(Vec::from("not uploaded")),
    };
    assert_eq!(snapshot.upload_feedback(options), Ok(()));
}

#[test]
fn rollout_trace_stays_noop_in_core_without_standalone_crate() {
    let workspace_cargo = read_toml(&workspace_root().join("Cargo.toml"));
    let workspace_members = workspace_cargo["workspace"]["members"]
        .as_array()
        .expect("workspace members should be an array");
    assert!(!workspace_members.contains(&Value::String("rollout-trace".to_string())));
    assert_no_workspace_dependencies(
        &read_toml(&workspace_root().join("core/Cargo.toml")),
        &["codex-rollout-trace"],
    );

    let trace = codex_core::rollout_trace::ThreadTraceContext::disabled();
    assert_eq!(trace.is_enabled(), false);
    assert_eq!(
        trace
            .start_child_thread_trace_or_disabled(
                codex_core::rollout_trace::ThreadStartedTraceMetadata {
                    thread_id: "child".to_string(),
                    agent_path: "/child".to_string(),
                    task_name: Some("child".to_string()),
                    nickname: None,
                    agent_role: None,
                    session_source: codex_protocol::protocol::SessionSource::Cli,
                    cwd: workspace_root(),
                    rollout_path: None,
                    model: "test-model".to_string(),
                    provider_name: "test-provider".to_string(),
                    approval_policy: "never".to_string(),
                    sandbox_policy: "danger-full-access".to_string(),
                },
            )
            .is_enabled(),
        false
    );
    let err = codex_core::rollout_trace::replay_bundle(&workspace_root())
        .expect_err("rollout tracing should not replay bundles in the no-op shim");
    assert!(err.to_string().contains("implementation has been removed"));
}

fn assert_no_workspace_dependencies(cargo: &Value, dependency_names: &[&str]) {
    let dependencies = cargo["dependencies"]
        .as_table()
        .expect("Cargo.toml dependencies should be a table");
    let present = dependency_names
        .iter()
        .filter(|dependency_name| dependencies.contains_key(**dependency_name))
        .copied()
        .collect::<Vec<_>>();
    assert_eq!(present, Vec::<&str>::new());
}

fn cargo_manifests(root: &Path) -> Vec<PathBuf> {
    let mut manifests = Vec::new();
    collect_cargo_manifests(root, &mut manifests);
    manifests
}

fn collect_cargo_manifests(dir: &Path, manifests: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("failed to read directory {}: {err}", dir.display()));
    for entry in entries {
        let entry = entry.unwrap_or_else(|err| {
            panic!(
                "failed to read directory entry under {}: {err}",
                dir.display()
            )
        });
        let path = entry.path();
        let file_name = entry.file_name();
        if file_name == "target" || file_name == ".git" {
            continue;
        }
        if path.is_dir() {
            collect_cargo_manifests(&path, manifests);
        } else if file_name == "Cargo.toml" {
            manifests.push(path);
        }
    }
}

fn manifest_uses_dependency(manifest: &Value, dependency_name: &str) -> bool {
    [
        "dependencies",
        "dev-dependencies",
        "build-dependencies",
        "workspace.dependencies",
    ]
    .iter()
    .any(|table_path| table_contains_dependency(manifest, table_path, dependency_name))
}

fn table_contains_dependency(manifest: &Value, table_path: &str, dependency_name: &str) -> bool {
    let mut value = manifest;
    for segment in table_path.split('.') {
        let Some(next_value) = value.get(segment) else {
            return false;
        };
        value = next_value;
    }
    value
        .as_table()
        .is_some_and(|dependencies| dependencies.contains_key(dependency_name))
}

fn git_treeish_exists(repo: &Path, rev: &str) -> bool {
    git_cat_file_exists(repo, &format!("{rev}^{{tree}}"))
}

fn git_tree_has_path(repo: &Path, rev: &str, path: &str) -> bool {
    git_cat_file_exists(repo, &format!("{rev}:{path}"))
}

fn git_cat_file_exists(repo: &Path, object: &str) -> bool {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .arg("cat-file")
        .arg("-e")
        .arg(object)
        .output()
        .unwrap_or_else(|err| panic!("failed to run git cat-file for {object}: {err}"));

    output.status.success()
}
