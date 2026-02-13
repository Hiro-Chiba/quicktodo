use std::path::{Path, PathBuf};
use std::process::Command;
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
        "tui-todo-e2e-{}-{}-{}",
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

#[test]
fn cli_e2e_basic_flow() {
    let dir = unique_temp_dir();

    run_ok(&dir, &["init"]);

    run_ok(&dir, &["add", "task one"]);
    run_ok(&dir, &["add", "task two"]);

    let list_before = run_ok(&dir, &["list"]);
    assert!(list_before.contains("1: [ ] task one"));
    assert!(list_before.contains("2: [ ] task two"));

    run_ok(&dir, &["done", "1"]);
    let list_after_done = run_ok(&dir, &["list"]);
    assert!(list_after_done.contains("1: [x] task one"));

    run_ok(&dir, &["delete", "2"]);
    let list_after_delete = run_ok(&dir, &["list"]);
    assert!(list_after_delete.contains("1: [x] task one"));
    assert!(!list_after_delete.contains("task two"));

    run_ok(&dir, &["clear", "-f"]);
    let list_after_clear = run_ok(&dir, &["list"]);
    assert!(list_after_clear.contains("No tasks."));

    std::fs::remove_dir_all(&dir).expect("failed to cleanup temp dir");
}
