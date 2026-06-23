use super::resolve_worktree_cwd_for_startup;
use pretty_assertions::assert_eq;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use tempfile::TempDir;
use tempfile::tempdir;

#[test]
fn startup_worktree_option_sets_exec_cwd_to_resolved_worktree() {
    let fixture = git_repo_with_origin_master();

    let resolved =
        resolve_worktree_cwd_for_startup(Some("feature-a"), Some(fixture.repo.as_path()))
            .expect("worktree cwd should resolve");

    let expected = fixture
        .temp
        .path()
        .join("repo-feature-a")
        .canonicalize()
        .expect("worktree should exist");
    assert_eq!(resolved.as_deref(), Some(expected.as_path()));
}

fn git_repo_with_origin_master() -> GitFixture {
    let temp = tempdir().expect("tempdir");
    let repo = temp.path().join("repo");
    std::fs::create_dir(&repo).expect("create repo dir");
    git(&repo, ["init", "-b", "master"]);
    git(&repo, ["config", "user.name", "Codex Test"]);
    git(&repo, ["config", "user.email", "codex@example.test"]);
    std::fs::write(repo.join("README.md"), "hello\n").expect("write readme");
    git(&repo, ["add", "README.md"]);
    git(&repo, ["commit", "-m", "initial"]);
    git(&repo, ["remote", "add", "origin", "."]);
    let head = git_stdout(&repo, ["rev-parse", "HEAD"]);
    git(&repo, ["update-ref", "refs/remotes/origin/master", &head]);
    GitFixture { temp, repo }
}

struct GitFixture {
    temp: TempDir,
    repo: PathBuf,
}

fn git<const N: usize>(cwd: &Path, args: [&str; N]) {
    let output = Command::new("git")
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn git_stdout<const N: usize>(cwd: &Path, args: [&str; N]) -> String {
    let output = Command::new("git")
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("utf8 git stdout")
        .trim()
        .to_string()
}
