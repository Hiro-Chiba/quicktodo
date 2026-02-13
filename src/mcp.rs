use std::collections::HashSet;
use std::io::{self, BufRead, Write};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::storage;
use crate::todo::Todo;

#[derive(Deserialize)]
struct JsonRpcRequest {
    #[allow(dead_code)]
    jsonrpc: String,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Serialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Serialize)]
struct JsonRpcError {
    code: i32,
    message: String,
}

const SERVER_NAME: &str = "tui-todo";
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn run() -> anyhow::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }

        let response = match serde_json::from_str::<JsonRpcRequest>(&line) {
            Ok(request) => handle_request(request),
            Err(e) => Some(JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id: Value::Null,
                result: None,
                error: Some(JsonRpcError {
                    code: -32700,
                    message: format!("Parse error: {}", e),
                }),
            }),
        };

        // 通知（idなし）の場合はレスポンスを返さない
        if let Some(response) = response {
            let response_json = serde_json::to_string(&response)?;
            writeln!(stdout, "{}", response_json)?;
            stdout.flush()?;
        }
    }

    Ok(())
}

fn handle_request(request: JsonRpcRequest) -> Option<JsonRpcResponse> {
    // 通知（idなし）かリクエスト（idあり）かを判定
    let is_notification = request.id.is_none();
    let id = request.id.unwrap_or(Value::Null);

    // 通知の処理（レスポンス不要）
    if is_notification {
        // notifications/* や unknown な通知は無視（エラーを返さない）
        return None;
    }

    // リクエストの処理（レスポンス必要）
    let result = match request.method.as_str() {
        "initialize" => handle_initialize(),
        "tools/list" => handle_tools_list(),
        "tools/call" => handle_tools_call(&request.params),
        _ => Err((-32601, format!("Method not found: {}", request.method))),
    };

    Some(match result {
        Ok(value) => JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(value),
            error: None,
        },
        Err((code, message)) => JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(JsonRpcError { code, message }),
        },
    })
}

fn handle_initialize() -> Result<Value, (i32, String)> {
    Ok(json!({
        "protocolVersion": "2024-11-05",
        "capabilities": {
            "tools": {}
        },
        "serverInfo": {
            "name": SERVER_NAME,
            "version": SERVER_VERSION
        }
    }))
}

fn handle_tools_list() -> Result<Value, (i32, String)> {
    Ok(json!({
        "tools": [
            {
                "name": "tui_todo_add",
                "description": "Add task",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "text": { "type": "string" }
                    },
                    "required": ["text"]
                }
            },
            {
                "name": "tui_todo_list",
                "description": "List tasks with status",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "tui_todo_toggle",
                "description": "Toggle done/undone",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "number": { "type": "integer" }
                    },
                    "required": ["number"]
                }
            },
            {
                "name": "tui_todo_delete",
                "description": "Delete task",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "number": { "type": "integer" }
                    },
                    "required": ["number"]
                }
            },
            {
                "name": "tui_todo_init",
                "description": "Init local storage",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "tui_todo_clear",
                "description": "Delete all tasks",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "tui_todo_edit",
                "description": "Edit task text",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "number": { "type": "integer" },
                        "text": { "type": "string" }
                    },
                    "required": ["number", "text"]
                }
            },
            {
                "name": "tui_todo_toggle_important",
                "description": "Toggle important flag",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "number": { "type": "integer" }
                    },
                    "required": ["number"]
                }
            },
            {
                "name": "tui_todo_apply_priority_order",
                "description": "Apply AI-provided priority order (completed tasks stay at end)",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "ordered_numbers": {
                            "type": "array",
                            "items": { "type": "integer" }
                        }
                    },
                    "required": ["ordered_numbers"]
                }
            }
        ]
    }))
}

fn handle_tools_call(params: &Value) -> Result<Value, (i32, String)> {
    let name = params
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or((-32602, "Missing tool name".to_string()))?;

    let arguments = params.get("arguments").unwrap_or(&Value::Null);

    let result = match name {
        "tui_todo_add" => tool_add(arguments),
        "tui_todo_list" => tool_list(),
        "tui_todo_toggle" => tool_toggle(arguments),
        "tui_todo_delete" => tool_delete(arguments),
        "tui_todo_init" => tool_init(),
        "tui_todo_clear" => tool_clear(),
        "tui_todo_edit" => tool_edit(arguments),
        "tui_todo_toggle_important" => tool_toggle_important(arguments),
        "tui_todo_apply_priority_order" => tool_apply_priority_order(arguments),
        _ => Err(format!("Unknown tool: {}", name)),
    };

    match result {
        Ok(text) => Ok(json!({
            "content": [
                {
                    "type": "text",
                    "text": text
                }
            ]
        })),
        Err(e) => Ok(json!({
            "content": [
                {
                    "type": "text",
                    "text": format!("Error: {}", e)
                }
            ],
            "isError": true
        })),
    }
}

fn tool_add(arguments: &Value) -> Result<String, String> {
    let text = arguments
        .get("text")
        .and_then(|v| v.as_str())
        .ok_or("Missing 'text' argument")?;

    let (mut todos, mtime) = storage::load_todos_with_timestamp().map_err(|e| e.to_string())?;
    todos.push(Todo::new(text.to_string()));

    // 競合チェック
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = storage::get_modified_time() {
            if current_mtime > last_mtime {
                return Err("File was modified by another process. Please retry.".to_string());
            }
        }
    }

    storage::save_todos(&todos).map_err(|e| e.to_string())?;

    Ok(format!("Added task: {}", text))
}

fn tool_list() -> Result<String, String> {
    let path = storage::get_storage_path().map_err(|e| e.to_string())?;
    let todos = storage::load_todos().map_err(|e| e.to_string())?;

    // Determine if local or global
    let home_dir = dirs::home_dir().ok_or("Home directory not found")?;
    let global_dir = home_dir.join(".tui-todo");
    let location = if !path.starts_with(global_dir) {
        "local"
    } else {
        "global"
    };

    if todos.is_empty() {
        return Ok(format!("No tasks. [{}]", location));
    }

    let mut lines = Vec::new();
    for (i, todo) in todos.iter().enumerate() {
        let checkbox = if todo.completed { "[x]" } else { "[ ]" };
        if todo.important {
            lines.push(format!("{}: {} [!] {}", i + 1, checkbox, todo.text));
        } else {
            lines.push(format!("{}: {} {}", i + 1, checkbox, todo.text));
        }
    }

    let completed = todos.iter().filter(|t| t.completed).count();
    lines.push(format!(
        "---\n{}/{} done [{}]",
        completed,
        todos.len(),
        location
    ));

    Ok(lines.join("\n"))
}

fn tool_toggle(arguments: &Value) -> Result<String, String> {
    let number = arguments
        .get("number")
        .and_then(|v| v.as_u64())
        .ok_or("Missing 'number' argument")? as usize;

    if number == 0 {
        return Err("Task number must be >= 1".to_string());
    }

    let (mut todos, mtime) = storage::load_todos_with_timestamp().map_err(|e| e.to_string())?;
    let index = number - 1;

    if index >= todos.len() {
        return Err(format!(
            "Task {} not found (total: {})",
            number,
            todos.len()
        ));
    }

    todos[index].completed = !todos[index].completed;

    // 競合チェック
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = storage::get_modified_time() {
            if current_mtime > last_mtime {
                return Err("File was modified by another process. Please retry.".to_string());
            }
        }
    }

    storage::save_todos(&todos).map_err(|e| e.to_string())?;

    if todos[index].completed {
        Ok(format!("Completed: {}", todos[index].text))
    } else {
        Ok(format!("Uncompleted: {}", todos[index].text))
    }
}

fn tool_delete(arguments: &Value) -> Result<String, String> {
    let number = arguments
        .get("number")
        .and_then(|v| v.as_u64())
        .ok_or("Missing 'number' argument")? as usize;

    if number == 0 {
        return Err("Task number must be >= 1".to_string());
    }

    let (mut todos, mtime) = storage::load_todos_with_timestamp().map_err(|e| e.to_string())?;
    let index = number - 1;

    if index >= todos.len() {
        return Err(format!(
            "Task {} not found (total: {})",
            number,
            todos.len()
        ));
    }

    let removed = todos.remove(index);

    // 競合チェック
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = storage::get_modified_time() {
            if current_mtime > last_mtime {
                return Err("File was modified by another process. Please retry.".to_string());
            }
        }
    }

    storage::save_todos(&todos).map_err(|e| e.to_string())?;

    Ok(format!("Deleted: {}", removed.text))
}

fn tool_init() -> Result<String, String> {
    let path = storage::init_local().map_err(|e| e.to_string())?;
    Ok(format!("Initialized local: {}", path.display()))
}

fn tool_clear() -> Result<String, String> {
    let (todos, mtime) = storage::load_todos_with_timestamp().map_err(|e| e.to_string())?;
    let count = todos.len();

    if count == 0 {
        return Ok("No tasks to clear.".to_string());
    }

    // 競合チェック
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = storage::get_modified_time() {
            if current_mtime > last_mtime {
                return Err("File was modified by another process. Please retry.".to_string());
            }
        }
    }

    storage::save_todos(&[]).map_err(|e| e.to_string())?;
    Ok(format!("Cleared {} task(s).", count))
}

fn tool_edit(arguments: &Value) -> Result<String, String> {
    let number = arguments
        .get("number")
        .and_then(|v| v.as_u64())
        .ok_or("Missing 'number' argument")? as usize;

    let text = arguments
        .get("text")
        .and_then(|v| v.as_str())
        .ok_or("Missing 'text' argument")?;

    if number == 0 {
        return Err("Task number must be >= 1".to_string());
    }

    let (mut todos, mtime) = storage::load_todos_with_timestamp().map_err(|e| e.to_string())?;
    let index = number - 1;

    if index >= todos.len() {
        return Err(format!(
            "Task {} not found (total: {})",
            number,
            todos.len()
        ));
    }

    let old_text = todos[index].text.clone();
    todos[index].text = text.to_string();

    // 競合チェック
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = storage::get_modified_time() {
            if current_mtime > last_mtime {
                return Err("File was modified by another process. Please retry.".to_string());
            }
        }
    }

    storage::save_todos(&todos).map_err(|e| e.to_string())?;

    Ok(format!("Edited: \"{}\" -> \"{}\"", old_text, text))
}

fn tool_toggle_important(arguments: &Value) -> Result<String, String> {
    let number = arguments
        .get("number")
        .and_then(|v| v.as_u64())
        .ok_or("Missing 'number' argument")? as usize;

    if number == 0 {
        return Err("Task number must be >= 1".to_string());
    }

    let (mut todos, mtime) = storage::load_todos_with_timestamp().map_err(|e| e.to_string())?;
    let index = number - 1;

    if index >= todos.len() {
        return Err(format!(
            "Task {} not found (total: {})",
            number,
            todos.len()
        ));
    }

    todos[index].important = !todos[index].important;

    // 競合チェック
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = storage::get_modified_time() {
            if current_mtime > last_mtime {
                return Err("File was modified by another process. Please retry.".to_string());
            }
        }
    }

    storage::save_todos(&todos).map_err(|e| e.to_string())?;

    if todos[index].important {
        Ok(format!("Marked important: {}", todos[index].text))
    } else {
        Ok(format!("Unmarked important: {}", todos[index].text))
    }
}

fn tool_apply_priority_order(arguments: &Value) -> Result<String, String> {
    let ordered_numbers = arguments
        .get("ordered_numbers")
        .and_then(|v| v.as_array())
        .ok_or("Missing 'ordered_numbers' argument")?
        .iter()
        .enumerate()
        .map(|(i, v)| {
            v.as_u64()
                .map(|n| n as usize)
                .ok_or_else(|| format!("ordered_numbers[{}] must be an integer", i))
        })
        .collect::<Result<Vec<_>, _>>()?;

    let (mut todos, mtime) = storage::load_todos_with_timestamp().map_err(|e| e.to_string())?;
    let applied = apply_priority_order(&mut todos, &ordered_numbers)?;

    // 競合チェック
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = storage::get_modified_time() {
            if current_mtime > last_mtime {
                return Err("File was modified by another process. Please retry.".to_string());
            }
        }
    }

    storage::save_todos(&todos).map_err(|e| e.to_string())?;
    Ok(format!(
        "Applied priority order to {} task(s). Completed tasks kept at end.",
        applied
    ))
}

fn apply_priority_order(todos: &mut Vec<Todo>, ordered_numbers: &[usize]) -> Result<usize, String> {
    let total = todos.len();
    let mut seen = HashSet::new();
    let mut ordered_indices = Vec::with_capacity(ordered_numbers.len());

    for number in ordered_numbers {
        if *number == 0 {
            return Err("Task number must be >= 1".to_string());
        }
        if *number > total {
            return Err(format!("Task {} not found (total: {})", number, total));
        }
        let index = number - 1;
        if !seen.insert(index) {
            return Err(format!("Duplicate task number: {}", number));
        }
        ordered_indices.push(index);
    }

    let mut incomplete = Vec::new();
    let mut complete = Vec::new();
    for (i, todo) in todos.iter().cloned().enumerate() {
        if todo.completed {
            complete.push(todo);
        } else {
            incomplete.push((i, todo));
        }
    }

    let mut reordered = Vec::new();
    for index in ordered_indices {
        if let Some(pos) = incomplete
            .iter()
            .position(|(original_index, _)| *original_index == index)
        {
            let (_, todo) = incomplete.remove(pos);
            reordered.push(todo);
        }
    }

    let applied = reordered.len();
    for (_, todo) in incomplete {
        reordered.push(todo);
    }
    reordered.extend(complete);
    *todos = reordered;

    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct StorageGuard {
        dir: PathBuf,
    }

    impl StorageGuard {
        fn new() -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time before unix epoch")
                .as_nanos();
            let dir = std::env::temp_dir().join(format!(
                "tui-todo-mcp-unit-{}-{}",
                std::process::id(),
                nanos
            ));
            std::fs::create_dir_all(&dir).expect("failed to create temp dir");
            let path = dir.join("todos.md");
            storage::set_test_storage_path(Some(path));
            Self { dir }
        }
    }

    impl Drop for StorageGuard {
        fn drop(&mut self) {
            storage::set_test_storage_path(None);
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn make(text: &str, completed: bool) -> Todo {
        Todo {
            text: text.to_string(),
            completed,
            important: false,
        }
    }

    fn response_text(value: &Value) -> &str {
        value["content"][0]["text"]
            .as_str()
            .expect("content[0].text should be string")
    }

    #[test]
    fn handle_request_ignores_notifications() {
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: None,
            method: "initialize".to_string(),
            params: Value::Null,
        };

        assert!(handle_request(request).is_none());
    }

    #[test]
    fn handle_request_returns_method_not_found_error() {
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(1)),
            method: "unknown/method".to_string(),
            params: Value::Null,
        };

        let response = handle_request(request).expect("request should return response");
        let error = response.error.expect("error should exist");
        assert_eq!(error.code, -32601);
        assert!(error.message.contains("Method not found"));
    }

    #[test]
    fn tools_list_contains_new_priority_tools() {
        let value = handle_tools_list().expect("tools/list should succeed");
        let tools = value["tools"].as_array().expect("tools should be array");
        let names: Vec<&str> = tools
            .iter()
            .map(|t| t["name"].as_str().expect("tool name should be string"))
            .collect();

        assert!(names.contains(&"tui_todo_toggle_important"));
        assert!(names.contains(&"tui_todo_apply_priority_order"));
    }

    #[test]
    fn tools_call_requires_name() {
        let err = handle_tools_call(&json!({})).expect_err("missing name should fail");
        assert_eq!(err.0, -32602);
    }

    #[test]
    fn tools_call_unknown_tool_sets_is_error() {
        let value = handle_tools_call(&json!({
            "name": "tui_todo_unknown_tool",
            "arguments": {}
        }))
        .expect("wrapper should return isError response");

        assert_eq!(value["isError"], json!(true));
        assert!(response_text(&value).contains("Unknown tool"));
    }

    #[test]
    fn tools_call_toggle_important_requires_number() {
        let value = handle_tools_call(&json!({
            "name": "tui_todo_toggle_important",
            "arguments": {}
        }))
        .expect("wrapper should return isError response");

        assert_eq!(value["isError"], json!(true));
        assert!(response_text(&value).contains("Missing 'number' argument"));
    }

    #[test]
    fn tools_call_priority_order_requires_integer_items() {
        let value = handle_tools_call(&json!({
            "name": "tui_todo_apply_priority_order",
            "arguments": {
                "ordered_numbers": [1, "x", 2]
            }
        }))
        .expect("wrapper should return isError response");

        assert_eq!(value["isError"], json!(true));
        assert!(response_text(&value).contains("ordered_numbers[1] must be an integer"));
    }

    #[test]
    fn tools_call_priority_order_requires_argument() {
        let value = handle_tools_call(&json!({
            "name": "tui_todo_apply_priority_order",
            "arguments": {}
        }))
        .expect("wrapper should return isError response");

        assert_eq!(value["isError"], json!(true));
        assert!(response_text(&value).contains("Missing 'ordered_numbers' argument"));
    }

    #[test]
    fn apply_priority_order_keeps_completed_at_end() {
        let mut todos = vec![
            make("A", false),
            make("B", true),
            make("C", false),
            make("D", false),
        ];

        let applied = apply_priority_order(&mut todos, &[4, 1]).expect("should reorder");

        assert_eq!(applied, 2);
        let texts: Vec<&str> = todos.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(texts, vec!["D", "A", "C", "B"]);
        assert!(todos.last().expect("has element").completed);
    }

    #[test]
    fn apply_priority_order_rejects_duplicate_numbers() {
        let mut todos = vec![make("A", false), make("B", false)];
        let err = apply_priority_order(&mut todos, &[1, 1]).expect_err("should fail");
        assert!(err.contains("Duplicate"));
    }

    #[test]
    fn apply_priority_order_rejects_out_of_range() {
        let mut todos = vec![make("A", false), make("B", false)];
        let err = apply_priority_order(&mut todos, &[3]).expect_err("should fail");
        assert!(err.contains("not found"));
    }

    #[test]
    fn mcp_tools_happy_path_flow() {
        let _guard = StorageGuard::new();

        let add_a = tool_add(&json!({ "text": "A task" })).expect("add should succeed");
        assert!(add_a.contains("Added task"));
        let add_b = tool_add(&json!({ "text": "B task" })).expect("add should succeed");
        assert!(add_b.contains("Added task"));

        let list_before = tool_list().expect("list should succeed");
        assert!(list_before.contains("1: [ ] A task"));
        assert!(list_before.contains("2: [ ] B task"));

        let toggle = tool_toggle(&json!({ "number": 1 })).expect("toggle should succeed");
        assert!(toggle.contains("Completed"));

        let important =
            tool_toggle_important(&json!({ "number": 2 })).expect("important should succeed");
        assert!(important.contains("Marked important"));

        let edited = tool_edit(&json!({ "number": 2, "text": "B task updated" }))
            .expect("edit should succeed");
        assert!(edited.contains("Edited"));

        let deleted = tool_delete(&json!({ "number": 1 })).expect("delete should succeed");
        assert!(deleted.contains("Deleted"));

        let list_after = tool_list().expect("list should succeed");
        assert!(list_after.contains("1: [ ] [!] B task updated"));
        assert!(!list_after.contains("A task"));

        let cleared = tool_clear().expect("clear should succeed");
        assert!(cleared.contains("Cleared 1 task(s)."));
        let empty = tool_list().expect("list should succeed");
        assert!(empty.contains("No tasks."));
    }

    #[test]
    fn tool_apply_priority_order_accepts_empty_array_as_noop() {
        let _guard = StorageGuard::new();

        tool_add(&json!({ "text": "A task" })).expect("add should succeed");
        tool_add(&json!({ "text": "B task" })).expect("add should succeed");

        let before = tool_list().expect("list should succeed");
        let noop = tool_apply_priority_order(&json!({ "ordered_numbers": [] }))
            .expect("priority order should succeed");
        let after = tool_list().expect("list should succeed");

        assert!(noop.contains("Applied priority order to 0 task(s)."));
        assert_eq!(before, after);
    }
}
