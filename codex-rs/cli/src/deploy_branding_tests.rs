use super::CODEX_DISPLAY_VERSION;
use super::MultitoolCli;
use clap::CommandFactory;

#[test]
fn cli_uses_display_version_for_version_output() {
    let version_output = MultitoolCli::command().render_version().to_string();

    assert_eq!(
        version_output.trim(),
        format!("codex-cli {CODEX_DISPLAY_VERSION}")
    );
}

#[test]
fn deploy_script_builds_release_cli_locked_from_workspace_and_installs_to_install_root_bin() {
    let script = include_str!("../../../deploy.sh");

    let workspace_cd = script
        .find("cd \"$workspace_root\"")
        .expect("deploy script should cd to workspace root");
    let cargo_build = script
        .find("cargo build")
        .expect("deploy script should build with cargo");
    assert!(
        workspace_cd < cargo_build,
        "deploy script should enter codex-rs before building"
    );

    assert!(script.contains("workspace_root=\"$repo_root/codex-rs\""));
    assert!(script.contains("install_root=\"${CODEX_INSTALL_ROOT:-$HOME/.cargo}\""));
    assert!(script.contains("bin_dir=\"$install_root/bin\""));
    assert!(script.contains("codex_bin_path=\"$bin_dir/codex\""));
    assert!(script.contains(
        "cargo build \\\n  -p codex-cli \\\n  --bin codex \\\n  --release \\\n  --locked"
    ));
    assert!(script.contains("install -Dm755 target/release/codex \"$codex_bin_path\""));
}
