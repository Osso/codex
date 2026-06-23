use std::io::Write;
use std::process::Command;
use std::process::Stdio;

use pretty_assertions::assert_eq;

#[test]
fn binary_prints_transcript_path_from_stdin() -> Result<(), Box<dyn std::error::Error>> {
    let mut child = Command::new(codex_utils_cargo_bin::cargo_bin(
        "session_end_transcript_path",
    )?)
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .spawn()?;

    let mut stdin = child.stdin.take().expect("stdin is piped");
    stdin.write_all(br#"{"hook_event":{"transcript_path":"/tmp/session.jsonl"}}"#)?;
    drop(stdin);

    let output = child.wait_with_output()?;

    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout)?, "/tmp/session.jsonl\n");

    Ok(())
}

#[test]
fn binary_exits_silently_without_transcript_path() -> Result<(), Box<dyn std::error::Error>> {
    let mut child = Command::new(codex_utils_cargo_bin::cargo_bin(
        "session_end_transcript_path",
    )?)
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()?;

    let mut stdin = child.stdin.take().expect("stdin is piped");
    stdin.write_all(br#"{"hook_event":{}}"#)?;
    drop(stdin);

    let output = child.wait_with_output()?;

    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout)?, "");
    assert_eq!(String::from_utf8(output.stderr)?, "");

    Ok(())
}
