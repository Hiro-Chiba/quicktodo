use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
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
        "tui-todo-mcp-e2e-{}-{}-{}",
        std::process::id(),
        nanos,
        seq
    ));
    std::fs::create_dir_all(&dir).expect("failed to create temp dir");
    dir
}

struct McpHarness {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl McpHarness {
    fn spawn(cwd: &Path) -> Self {
        let exe = env!("CARGO_BIN_EXE_tui-todo");
        let mut child = Command::new(exe)
            .arg("mcp")
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("failed to start mcp server");

        let stdin = child.stdin.take().expect("stdin should be piped");
        let stdout = child.stdout.take().expect("stdout should be piped");

        Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            next_id: 1,
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;

        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params
        });

        writeln!(self.stdin, "{}", request).expect("failed to write request");
        self.stdin.flush().expect("failed to flush request");

        let mut line = String::new();
        loop {
            line.clear();
            let bytes = self
                .stdout
                .read_line(&mut line)
                .expect("failed to read response line");
            assert!(bytes > 0, "mcp process exited before responding");
            if !line.trim().is_empty() {
                break;
            }
        }

        let response: Value = serde_json::from_str(&line).expect("invalid json response");
        assert_eq!(response["jsonrpc"], json!("2.0"));
        assert_eq!(response["id"], json!(id));
        response
    }

    fn call_tool(&mut self, name: &str, arguments: Value) -> Value {
        self.request(
            "tools/call",
            json!({
                "name": name,
                "arguments": arguments
            }),
        )
    }

    fn call_tool_text(&mut self, name: &str, arguments: Value) -> String {
        let response = self.call_tool(name, arguments);

        if response["result"]["isError"] == json!(true) {
            panic!(
                "tool call failed: {}",
                response["result"]["content"][0]["text"]
                    .as_str()
                    .unwrap_or("unknown error")
            );
        }

        response["result"]["content"][0]["text"]
            .as_str()
            .expect("text response")
            .to_string()
    }

    fn shutdown(mut self) {
        drop(self.stdin);
        let status = self.child.wait().expect("failed to wait child");
        assert!(
            status.success(),
            "mcp process exited with {:?}",
            status.code()
        );
    }
}

#[test]
fn mcp_e2e_basic_flow_with_priority_and_important() {
    let dir = unique_temp_dir();
    let mut mcp = McpHarness::spawn(&dir);

    let init = mcp.request(
        "initialize",
        json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "test", "version": "0" }
        }),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], json!("tui-todo"));

    let tools = mcp.request("tools/list", json!({}));
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .expect("tools should be array")
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool name should be string"))
        .collect();
    assert!(names.contains(&"tui_todo_toggle_important"));
    assert!(names.contains(&"tui_todo_apply_priority_order"));

    mcp.call_tool_text("tui_todo_init", json!({}));
    mcp.call_tool_text("tui_todo_add", json!({ "text": "A task" }));
    mcp.call_tool_text("tui_todo_add", json!({ "text": "B task" }));
    mcp.call_tool_text("tui_todo_add", json!({ "text": "C task" }));
    mcp.call_tool_text("tui_todo_toggle", json!({ "number": 2 }));
    mcp.call_tool_text("tui_todo_toggle_important", json!({ "number": 2 }));

    let reorder = mcp.call_tool_text(
        "tui_todo_apply_priority_order",
        json!({ "ordered_numbers": [3, 1, 2] }),
    );
    assert!(reorder.contains("Completed tasks kept at end"));

    let list = mcp.call_tool_text("tui_todo_list", json!({}));
    assert!(list.contains("1: [ ] C task"), "unexpected list: {}", list);
    assert!(list.contains("2: [ ] A task"), "unexpected list: {}", list);
    assert!(
        list.contains("3: [x] [!] B task"),
        "unexpected list: {}",
        list
    );

    mcp.shutdown();
    std::fs::remove_dir_all(&dir).expect("failed to cleanup temp dir");
}

#[test]
fn mcp_e2e_error_paths_for_priority_and_important() {
    let dir = unique_temp_dir();
    let mut mcp = McpHarness::spawn(&dir);

    let _ = mcp.request(
        "initialize",
        json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "test", "version": "0" }
        }),
    );

    mcp.call_tool_text("tui_todo_init", json!({}));
    mcp.call_tool_text("tui_todo_add", json!({ "text": "A task" }));
    mcp.call_tool_text("tui_todo_add", json!({ "text": "B task" }));

    let duplicate = mcp.call_tool(
        "tui_todo_apply_priority_order",
        json!({ "ordered_numbers": [1, 1] }),
    );
    assert_eq!(duplicate["result"]["isError"], json!(true));
    let duplicate_text = duplicate["result"]["content"][0]["text"]
        .as_str()
        .expect("error text");
    assert!(duplicate_text.contains("Duplicate task number"));

    let out_of_range = mcp.call_tool(
        "tui_todo_apply_priority_order",
        json!({ "ordered_numbers": [99] }),
    );
    assert_eq!(out_of_range["result"]["isError"], json!(true));
    let out_of_range_text = out_of_range["result"]["content"][0]["text"]
        .as_str()
        .expect("error text");
    assert!(out_of_range_text.contains("not found"));

    let zero = mcp.call_tool(
        "tui_todo_apply_priority_order",
        json!({ "ordered_numbers": [0] }),
    );
    assert_eq!(zero["result"]["isError"], json!(true));
    let zero_text = zero["result"]["content"][0]["text"]
        .as_str()
        .expect("error text");
    assert!(zero_text.contains(">= 1"));

    let toggle_missing = mcp.call_tool("tui_todo_toggle_important", json!({ "number": 99 }));
    assert_eq!(toggle_missing["result"]["isError"], json!(true));
    let toggle_missing_text = toggle_missing["result"]["content"][0]["text"]
        .as_str()
        .expect("error text");
    assert!(toggle_missing_text.contains("not found"));

    let unknown = mcp.call_tool("tui_todo_unknown", json!({}));
    assert_eq!(unknown["result"]["isError"], json!(true));
    let unknown_text = unknown["result"]["content"][0]["text"]
        .as_str()
        .expect("error text");
    assert!(unknown_text.contains("Unknown tool"));

    let before = mcp.call_tool_text("tui_todo_list", json!({}));
    let noop = mcp.call_tool_text(
        "tui_todo_apply_priority_order",
        json!({ "ordered_numbers": [] }),
    );
    assert!(noop.contains("Applied priority order to 0 task(s)."));
    let after = mcp.call_tool_text("tui_todo_list", json!({}));
    assert_eq!(before, after);

    mcp.shutdown();
    std::fs::remove_dir_all(&dir).expect("failed to cleanup temp dir");
}
