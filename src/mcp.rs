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
            Err(e) => JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id: Value::Null,
                result: None,
                error: Some(JsonRpcError {
                    code: -32700,
                    message: format!("Parse error: {}", e),
                }),
            },
        };

        let response_json = serde_json::to_string(&response)?;
        writeln!(stdout, "{}", response_json)?;
        stdout.flush()?;
    }

    Ok(())
}

fn handle_request(request: JsonRpcRequest) -> JsonRpcResponse {
    let id = request.id.unwrap_or(Value::Null);

    let result = match request.method.as_str() {
        "initialize" => handle_initialize(),
        "tools/list" => handle_tools_list(),
        "tools/call" => handle_tools_call(&request.params),
        "notifications/initialized" => return JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(Value::Null),
            error: None,
        },
        _ => Err((-32601, format!("Method not found: {}", request.method))),
    };

    match result {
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
    }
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
                "description": "Add a new task to the todo list",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "text": {
                            "type": "string",
                            "description": "The task text to add"
                        }
                    },
                    "required": ["text"]
                }
            },
            {
                "name": "tui_todo_list",
                "description": "List all tasks in the todo list",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "tui_todo_toggle",
                "description": "Toggle task completion status (mark as done or undone)",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "number": {
                            "type": "integer",
                            "description": "The task number (1-indexed)"
                        }
                    },
                    "required": ["number"]
                }
            },
            {
                "name": "tui_todo_delete",
                "description": "Delete a task from the todo list",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "number": {
                            "type": "integer",
                            "description": "The task number (1-indexed)"
                        }
                    },
                    "required": ["number"]
                }
            },
            {
                "name": "tui_todo_init",
                "description": "Initialize local .tui-todo/ in current directory for project-specific task management",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "tui_todo_path",
                "description": "Show the current storage path (local or global)",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "tui_todo_status",
                "description": "Get todo list status summary (total, completed, pending counts and storage path)",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            }
        ]
    }))
}

fn handle_tools_call(params: &Value) -> Result<Value, (i32, String)> {
    let name = params.get("name")
        .and_then(|v| v.as_str())
        .ok_or((-32602, "Missing tool name".to_string()))?;

    let arguments = params.get("arguments").unwrap_or(&Value::Null);

    let result = match name {
        "tui_todo_add" => tool_add(arguments),
        "tui_todo_list" => tool_list(),
        "tui_todo_toggle" => tool_toggle(arguments),
        "tui_todo_delete" => tool_delete(arguments),
        "tui_todo_init" => tool_init(),
        "tui_todo_path" => tool_path(),
        "tui_todo_status" => tool_status(),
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
    let text = arguments.get("text")
        .and_then(|v| v.as_str())
        .ok_or("Missing 'text' argument")?;

    let mut todos = storage::load_todos().map_err(|e| e.to_string())?;
    todos.push(Todo::new(text.to_string()));
    storage::save_todos(&todos).map_err(|e| e.to_string())?;

    Ok(format!("Added task: {}", text))
}

fn tool_list() -> Result<String, String> {
    let todos = storage::load_todos().map_err(|e| e.to_string())?;

    if todos.is_empty() {
        return Ok("No tasks.".to_string());
    }

    let mut lines = Vec::new();
    for (i, todo) in todos.iter().enumerate() {
        let checkbox = if todo.completed { "[x]" } else { "[ ]" };
        lines.push(format!("{}: {} {}", i + 1, checkbox, todo.text));
    }

    Ok(lines.join("\n"))
}

fn tool_toggle(arguments: &Value) -> Result<String, String> {
    let number = arguments.get("number")
        .and_then(|v| v.as_u64())
        .ok_or("Missing 'number' argument")? as usize;

    if number == 0 {
        return Err("Task number must be >= 1".to_string());
    }

    let mut todos = storage::load_todos().map_err(|e| e.to_string())?;
    let index = number - 1;

    if index >= todos.len() {
        return Err(format!("Task {} not found (total: {})", number, todos.len()));
    }

    todos[index].completed = !todos[index].completed;
    storage::save_todos(&todos).map_err(|e| e.to_string())?;

    if todos[index].completed {
        Ok(format!("Completed: {}", todos[index].text))
    } else {
        Ok(format!("Uncompleted: {}", todos[index].text))
    }
}

fn tool_delete(arguments: &Value) -> Result<String, String> {
    let number = arguments.get("number")
        .and_then(|v| v.as_u64())
        .ok_or("Missing 'number' argument")? as usize;

    if number == 0 {
        return Err("Task number must be >= 1".to_string());
    }

    let mut todos = storage::load_todos().map_err(|e| e.to_string())?;
    let index = number - 1;

    if index >= todos.len() {
        return Err(format!("Task {} not found (total: {})", number, todos.len()));
    }

    let removed = todos.remove(index);
    storage::save_todos(&todos).map_err(|e| e.to_string())?;

    Ok(format!("Deleted: {}", removed.text))
}

fn tool_init() -> Result<String, String> {
    let path = storage::init_local().map_err(|e| e.to_string())?;
    Ok(format!("Initialized: {}", path.display()))
}

fn tool_path() -> Result<String, String> {
    let path = storage::get_storage_path().map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

fn tool_status() -> Result<String, String> {
    let path = storage::get_storage_path().map_err(|e| e.to_string())?;
    let todos = storage::load_todos().map_err(|e| e.to_string())?;

    let total = todos.len();
    let completed = todos.iter().filter(|t| t.completed).count();
    let pending = total - completed;

    // Determine if local or global
    let home_dir = dirs::home_dir().ok_or("Home directory not found")?;
    let path_str = path.display().to_string();
    let location = if path_str.contains(".tui-todo") && !path.starts_with(&home_dir.join(".tui-todo")) {
        "local"
    } else {
        "global"
    };

    Ok(format!(
        "Storage: {} ({})\nTasks: {} total, {} completed, {} pending",
        path.display(),
        location,
        total,
        completed,
        pending
    ))
}
