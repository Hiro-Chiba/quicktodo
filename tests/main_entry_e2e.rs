mod common;

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{json, Value};

#[test]
fn main_dispatches_to_cli_command() {
    let dir = common::unique_temp_dir("quicktodo-main-e2e");
    let exe = env!("CARGO_BIN_EXE_quicktodo");

    let init = Command::new(exe)
        .arg("init")
        .current_dir(&dir)
        .output()
        .expect("failed to run quicktodo init");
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
        .expect("failed to run quicktodo list");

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
    let dir = common::unique_temp_dir("quicktodo-main-e2e");
    let exe = env!("CARGO_BIN_EXE_quicktodo");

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
    assert_eq!(response["result"]["serverInfo"]["name"], json!("quicktodo"));

    drop(stdin);
    let status = child.wait().expect("failed to wait process");
    assert!(
        status.success(),
        "mcp process exited with {:?}",
        status.code()
    );

    std::fs::remove_dir_all(&dir).expect("failed to cleanup temp dir");
}
