use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir() -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time before unix epoch")
        .as_nanos();
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tui-todo-clear-e2e-{}-{}-{}",
        std::process::id(),
        nanos,
        seq
    ));
    std::fs::create_dir_all(&dir).expect("failed to create temp dir");
    dir
}

fn run_ok(cwd: &Path, args: &[&str]) -> String {
    let exe = env!("CARGO_BIN_EXE_tui-todo");
    let output = Command::new(exe)
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("failed to run tui-todo");

    assert!(
        output.status.success(),
        "command failed: {:?}\nstdout: {}\nstderr: {}",
        args,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );

    String::from_utf8_lossy(&output.stdout).to_string()
}

fn run_with_input(cwd: &Path, args: &[&str], input: &str) -> String {
    let exe = env!("CARGO_BIN_EXE_tui-todo");
    let mut child = Command::new(exe)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to start tui-todo");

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
    let dir = unique_temp_dir();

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

    let empty = run_with_input(&dir, &["clear"], "\n");
    assert!(empty.contains("No tasks to clear."));

    std::fs::remove_dir_all(&dir).expect("failed to cleanup temp dir");
}
