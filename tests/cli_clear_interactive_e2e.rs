mod common;

use common::{run_ok, unique_temp_dir};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn run_with_input(cwd: &Path, args: &[&str], input: &str) -> String {
    let exe = env!("CARGO_BIN_EXE_quicktodo");
    let mut child = Command::new(exe)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to start quicktodo");

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input.as_bytes())
            .expect("failed to write stdin");
    }

    let output = child.wait_with_output().expect("failed to wait process");
    assert!(
        output.status.success(),
        "command failed: {:?}\nstdout: {}\nstderr: {}",
        args,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );

    String::from_utf8_lossy(&output.stdout).to_string()
}

#[test]
fn clear_interactive_cancel_and_confirm_flow() {
    let dir = unique_temp_dir("quicktodo-clear-e2e");

    run_ok(&dir, &["init"]);
    run_ok(&dir, &["add", "task one"]);
    run_ok(&dir, &["add", "task two"]);

    let cancelled = run_with_input(&dir, &["clear"], "n\n");
    assert!(cancelled.contains("Delete all 2 task(s)? [y/N]"));
    assert!(cancelled.contains("Cancelled."));

    let list_after_cancel = run_ok(&dir, &["list"]);
    assert!(list_after_cancel.contains("1: [ ] task one"));
    assert!(list_after_cancel.contains("2: [ ] task two"));

    let confirmed = run_with_input(&dir, &["clear"], "y\n");
    assert!(confirmed.contains("Delete all 2 task(s)? [y/N]"));
    assert!(confirmed.contains("Cleared 2 task(s)."));

    let list_after_confirm = run_ok(&dir, &["list"]);
    assert!(list_after_confirm.contains("No tasks."));

    // An empty list exits without reading, so writing input here would race.
    let empty = run_ok(&dir, &["clear"]);
    assert!(empty.contains("No tasks to clear."));

    std::fs::remove_dir_all(&dir).expect("failed to cleanup temp dir");
}

#[test]
fn clear_rejects_changes_made_while_waiting_for_confirmation() {
    use std::io::Read;
    let dir = unique_temp_dir("quicktodo-clear-conflict");
    run_ok(&dir, &["init"]);
    run_ok(&dir, &["add", "original"]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_quicktodo"))
        .arg("clear")
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let prompt = "Delete all 1 task(s)? [y/N] ";
    let mut output = vec![0; prompt.len()];
    child
        .stdout
        .as_mut()
        .unwrap()
        .read_exact(&mut output)
        .unwrap();
    assert_eq!(String::from_utf8(output).unwrap(), prompt);
    run_ok(&dir, &["add", "added during confirmation"]);
    child.stdin.take().unwrap().write_all(b"y\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    let list = run_ok(&dir, &["list"]);
    assert!(list.contains("original"));
    assert!(list.contains("added during confirmation"));
    std::fs::remove_dir_all(dir).unwrap();
}
