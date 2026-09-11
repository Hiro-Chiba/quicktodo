mod tools;

use std::io::{self, BufRead, Read, Write};
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Deserialize)]
struct JsonRpcRequest {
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

impl JsonRpcResponse {
    fn success(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    fn error(id: Value, code: i32, message: String) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(JsonRpcError { code, message }),
        }
    }
}

const SERVER_NAME: &str = "quicktodo";
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");
const MAX_JSON_LINE_LENGTH: usize = 1_048_576; // 1MB

pub fn run() -> anyhow::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout().lock());

    let mut reader = stdin.lock();
    let mut line = Vec::new();
    loop {
        line.clear();
        let bytes = reader
            .by_ref()
            .take((MAX_JSON_LINE_LENGTH + 1) as u64)
            .read_until(b'\n', &mut line)?;
        if bytes == 0 {
            break;
        }
        let response = if line.len() > MAX_JSON_LINE_LENGTH {
            // Drain the rest without allocating for an arbitrarily large request.
            if line.last() != Some(&b'\n') {
                reader.skip_until(b'\n')?;
            }
            Some(JsonRpcResponse::error(
                Value::Null,
                -32700,
                "Request too large (max 1048576 bytes)".to_string(),
            ))
        } else if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        } else {
            parse_request(&line)
        };

        // 通知（idなし）の場合はレスポンスを返さない
        if let Some(response) = response {
            serde_json::to_writer(&mut stdout, &response)?;
            stdout.write_all(b"\n")?;
            stdout.flush()?;
        }
    }

    Ok(())
}

fn parse_request(line: &[u8]) -> Option<JsonRpcResponse> {
    let value: Value = match serde_json::from_slice(line) {
        Ok(value) => value,
        Err(error) => {
            return Some(JsonRpcResponse::error(
                Value::Null,
                -32700,
                format!("Parse error: {error}"),
            ))
        }
    };
    let id = value.get("id").cloned();
    match serde_json::from_value::<JsonRpcRequest>(value) {
        Ok(mut request) => {
            // Preserve an explicit null ID, which is distinct from a notification.
            request.id = id;
            handle_request(request)
        }
        Err(_) => Some(JsonRpcResponse::error(
            Value::Null,
            -32600,
            "Invalid Request".to_string(),
        )),
    }
}

fn handle_request(request: JsonRpcRequest) -> Option<JsonRpcResponse> {
    if request.jsonrpc != "2.0"
        || request
            .id
            .as_ref()
            .is_some_and(|id| !id.is_null() && !id.is_string() && !id.is_number())
    {
        return Some(JsonRpcResponse::error(
            Value::Null,
            -32600,
            "Invalid Request".to_string(),
        ));
    }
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
        "ping" => Ok(json!({})),
        "tools/list" => handle_tools_list(),
        "tools/call" => handle_tools_call(&request.params),
        _ => Err((-32601, format!("Method not found: {}", request.method))),
    };

    Some(match result {
        Ok(value) => JsonRpcResponse::success(id, value),
        Err((code, message)) => JsonRpcResponse::error(id, code, message),
    })
}

static INITIALIZE_RESULT: LazyLock<Value> = LazyLock::new(|| {
    json!({
        "protocolVersion": "2024-11-05",
        "capabilities": {
            "tools": {}
        },
        "serverInfo": {
            "name": SERVER_NAME,
            "version": SERVER_VERSION
        }
    })
});

static TOOLS_LIST_RESULT: LazyLock<Value> = LazyLock::new(|| {
    json!({
        "tools": [
            {
                "name": "quicktodo_add",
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
                "name": "quicktodo_list",
                "description": "List tasks with status",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "status": {
                            "type": "string",
                            "enum": ["all", "pending", "completed"]
                        }
                    }
                }
            },
            {
                "name": "quicktodo_toggle",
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
                "name": "quicktodo_delete",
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
                "name": "quicktodo_delete_multiple",
                "description": "Delete multiple tasks atomically",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "numbers": {
                            "type": "array",
                            "items": { "type": "integer" }
                        }
                    },
                    "required": ["numbers"]
                }
            },
            {
                "name": "quicktodo_init",
                "description": "Init local storage",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "quicktodo_clear",
                "description": "Delete all tasks",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "quicktodo_edit",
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
                "name": "quicktodo_toggle_important",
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
                "name": "quicktodo_toggle_multiple",
                "description": "Toggle done/undone for multiple tasks atomically",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "numbers": {
                            "type": "array",
                            "items": { "type": "integer" }
                        }
                    },
                    "required": ["numbers"]
                }
            },
            {
                "name": "quicktodo_apply_priority_order",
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
    })
});

fn handle_initialize() -> Result<Value, (i32, String)> {
    Ok(INITIALIZE_RESULT.clone())
}

fn handle_tools_list() -> Result<Value, (i32, String)> {
    Ok(TOOLS_LIST_RESULT.clone())
}

fn handle_tools_call(params: &Value) -> Result<Value, (i32, String)> {
    let name = params
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or((-32602, "Missing tool name".to_string()))?;

    let arguments = params.get("arguments").unwrap_or(&Value::Null);

    let result = tools::dispatch(name, arguments);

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

#[cfg(test)]
mod tests {
    use super::*;

    fn response_text(value: &Value) -> &str {
        value["content"][0]["text"]
            .as_str()
            .expect("content[0].text should be string")
    }

    #[test]
    fn malformed_json_and_invalid_envelopes_have_distinct_errors() {
        assert_eq!(parse_request(b"{").unwrap().error.unwrap().code, -32700);
        for request in [
            json!({"jsonrpc":"1.0", "id":1, "method":"ping"}),
            json!({"jsonrpc":"2.0", "id":{}, "method":"ping"}),
            json!({"jsonrpc":"2.0", "id":1, "method":42}),
            json!({}),
        ] {
            let response = parse_request(&serde_json::to_vec(&request).unwrap()).unwrap();
            assert_eq!(response.error.unwrap().code, -32600);
        }
    }

    #[test]
    fn null_id_is_answered_and_notifications_are_silent() {
        let response = parse_request(br#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#).unwrap();
        assert_eq!(response.id, Value::Null);
        assert_eq!(response.result, Some(json!({})));
        assert!(parse_request(br#"{"jsonrpc":"2.0","method":"ping"}"#).is_none());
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

        assert!(names.contains(&"quicktodo_toggle_important"));
        assert!(names.contains(&"quicktodo_apply_priority_order"));
        assert!(names.contains(&"quicktodo_delete_multiple"));
        assert!(names.contains(&"quicktodo_toggle_multiple"));

        let list_tool = tools
            .iter()
            .find(|t| t["name"] == "quicktodo_list")
            .expect("list tool should exist");
        let status_enum = list_tool["inputSchema"]["properties"]["status"]["enum"]
            .as_array()
            .expect("status enum should be array");
        assert_eq!(
            status_enum,
            &vec![json!("all"), json!("pending"), json!("completed")]
        );
    }

    #[test]
    fn tools_call_requires_name() {
        let err = handle_tools_call(&json!({})).expect_err("missing name should fail");
        assert_eq!(err.0, -32602);
    }

    #[test]
    fn tools_call_unknown_tool_sets_is_error() {
        let value = handle_tools_call(&json!({
            "name": "quicktodo_unknown_tool",
            "arguments": {}
        }))
        .expect("wrapper should return isError response");

        assert_eq!(value["isError"], json!(true));
        assert!(response_text(&value).contains("Unknown tool"));
    }

    #[test]
    fn tools_call_toggle_important_requires_number() {
        let value = handle_tools_call(&json!({
            "name": "quicktodo_toggle_important",
            "arguments": {}
        }))
        .expect("wrapper should return isError response");

        assert_eq!(value["isError"], json!(true));
        assert!(response_text(&value).contains("Missing 'number' argument"));
    }

    #[test]
    fn tools_call_delete_multiple_requires_numbers() {
        let value = handle_tools_call(&json!({
            "name": "quicktodo_delete_multiple",
            "arguments": {}
        }))
        .expect("wrapper should return isError response");

        assert_eq!(value["isError"], json!(true));
        assert!(response_text(&value).contains("Missing 'numbers' argument"));
    }

    #[test]
    fn tools_call_toggle_multiple_requires_numbers() {
        let value = handle_tools_call(&json!({
            "name": "quicktodo_toggle_multiple",
            "arguments": {}
        }))
        .expect("wrapper should return isError response");

        assert_eq!(value["isError"], json!(true));
        assert!(response_text(&value).contains("Missing 'numbers' argument"));
    }

    #[test]
    fn tools_call_list_rejects_invalid_status() {
        let value = handle_tools_call(&json!({
            "name": "quicktodo_list",
            "arguments": { "status": "invalid" }
        }))
        .expect("wrapper should return isError response");

        assert_eq!(value["isError"], json!(true));
        assert!(response_text(&value).contains("Invalid 'status' argument"));
    }

    #[test]
    fn tools_call_priority_order_requires_integer_items() {
        let value = handle_tools_call(&json!({
            "name": "quicktodo_apply_priority_order",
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
            "name": "quicktodo_apply_priority_order",
            "arguments": {}
        }))
        .expect("wrapper should return isError response");

        assert_eq!(value["isError"], json!(true));
        assert!(response_text(&value).contains("Missing 'ordered_numbers' argument"));
    }
}
