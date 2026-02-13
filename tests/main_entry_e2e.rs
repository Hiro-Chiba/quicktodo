use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

fn unique_temp_dir() -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time before unix epoch")
        .as_nanos();
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tui-todo-main-e2e-{}-{}-{}",
        std::process::id(),
        nanos,
        seq
    ));
    std::fs::create_dir_all(&dir).expect("failed to create temp dir");
    dir
}

#[test]
fn main_dispatches_to_cli_command() {
    let dir = unique_temp_dir();
    let exe = env!("CARGO_BIN_EXE_tui-todo");

    let init = Command::new(exe)
        .arg("init")
        .current_dir(&dir)
        .output()
        .expect("failed to run tui-todo init");
    assert!(
        init.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&init.stdout),
        String::from_utf8_lossy(&init.stderr),
    );

    let output = Command::new(exe)
        .arg("list")
        .current_dir(&dir)
        .output()
        .expect("failed to run tui-todo list");

    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("No tasks."));

    std::fs::remove_dir_all(&dir).expect("failed to cleanup temp dir");
}

#[test]
fn main_dispatches_to_mcp_server() {
    let dir = unique_temp_dir();
    let exe = env!("CARGO_BIN_EXE_tui-todo");

    let mut child = Command::new(exe)
        .arg("mcp")
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to start mcp");

    let mut stdin = child.stdin.take().expect("stdin should exist");
    let stdout = child.stdout.take().expect("stdout should exist");
    let mut reader = BufReader::new(stdout);

    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "test", "version": "0" }
        }
    });
    writeln!(stdin, "{}", request).expect("failed to write request");
    stdin.flush().expect("failed to flush request");

    let mut line = String::new();
    reader
        .read_line(&mut line)
        .expect("failed to read response");
    assert!(!line.trim().is_empty(), "expected response line");

    let response: Value = serde_json::from_str(&line).expect("invalid json response");
    assert_eq!(response["jsonrpc"], json!("2.0"));
    assert_eq!(response["id"], json!(1));
    assert_eq!(response["result"]["serverInfo"]["name"], json!("tui-todo"));

    drop(stdin);
    let status = child.wait().expect("failed to wait process");
    assert!(
        status.success(),
        "mcp process exited with {:?}",
        status.code()
    );

    std::fs::remove_dir_all(&dir).expect("failed to cleanup temp dir");
}
