use serde_json::Value;

use crate::service;
use crate::storage;
use crate::todo::Todo;

pub(super) fn dispatch(name: &str, arguments: &Value) -> Result<String, String> {
    match name {
        "tui_todo_add" => tool_add(arguments),
        "tui_todo_list" => tool_list(arguments),
        "tui_todo_toggle" => tool_toggle(arguments),
        "tui_todo_delete" => tool_delete(arguments),
        "tui_todo_delete_multiple" => tool_delete_multiple(arguments),
        "tui_todo_init" => tool_init(),
        "tui_todo_clear" => tool_clear(),
        "tui_todo_edit" => tool_edit(arguments),
        "tui_todo_toggle_important" => tool_toggle_important(arguments),
        "tui_todo_toggle_multiple" => tool_toggle_multiple(arguments),
        "tui_todo_apply_priority_order" => tool_apply_priority_order(arguments),
        _ => Err(format!("Unknown tool: {}", name)),
    }
}

fn tool_add(arguments: &Value) -> Result<String, String> {
    let text = arguments
        .get("text")
        .and_then(|v| v.as_str())
        .ok_or("Missing 'text' argument")?;

    service::add_task(text).map_err(|e| e.0)?;
    Ok(format!("Added task: {}", text))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ListStatus {
    All,
    Pending,
    Completed,
}

fn parse_list_status(arguments: &Value) -> Result<ListStatus, String> {
    let Some(status) = arguments.get("status").and_then(|v| v.as_str()) else {
        return Ok(ListStatus::All);
    };

    match status {
        "all" => Ok(ListStatus::All),
        "pending" => Ok(ListStatus::Pending),
        "completed" => Ok(ListStatus::Completed),
        _ => Err("Invalid 'status' argument. Expected one of: all, pending, completed".to_string()),
    }
}

fn parse_number_list_argument(arguments: &Value, key: &str) -> Result<Vec<usize>, String> {
    arguments
        .get(key)
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("Missing '{}' argument", key))?
        .iter()
        .enumerate()
        .map(|(i, v)| {
            v.as_u64()
                .map(|n| n as usize)
                .ok_or_else(|| format!("{}[{}] must be an integer", key, i))
        })
        .collect()
}

fn parse_nonzero_number_argument(arguments: &Value) -> Result<usize, String> {
    let value = arguments
        .get("number")
        .ok_or("Missing 'number' argument")?;
    let number = value
        .as_u64()
        .ok_or("'number' must be a positive integer")? as usize;
    if number == 0 {
        return Err("Task number must be >= 1".to_string());
    }
    Ok(number)
}

fn tool_list(arguments: &Value) -> Result<String, String> {
    let status = parse_list_status(arguments)?;
    let path = storage::get_storage_path().map_err(|e| e.to_string())?;
    let (todos, _) = storage::load_todos().map_err(|e| e.to_string())?;

    // Determine if local or global
    let home_dir = dirs::home_dir().ok_or("Home directory not found")?;
    let global_dir = home_dir.join(storage::STORAGE_DIR_NAME);
    let location = if !path.starts_with(global_dir) {
        "local"
    } else {
        "global"
    };

    let total = todos.len();
    let completed = todos.iter().filter(|t| t.completed).count();
    let pending = total.saturating_sub(completed);

    if todos.is_empty() && status == ListStatus::All {
        return Ok(format!("No tasks. [{}]", location));
    }

    let filtered: Vec<(usize, &Todo)> = todos
        .iter()
        .enumerate()
        .filter(|(_, todo)| match status {
            ListStatus::All => true,
            ListStatus::Pending => !todo.completed,
            ListStatus::Completed => todo.completed,
        })
        .collect();

    let mut lines = Vec::with_capacity(filtered.len() + 1);
    for (i, todo) in filtered {
        let checkbox = if todo.completed { "[x]" } else { "[ ]" };
        if todo.important {
            lines.push(format!("{}: {} [!] {}", i + 1, checkbox, todo.text));
        } else {
            lines.push(format!("{}: {} {}", i + 1, checkbox, todo.text));
        }
    }

    if lines.is_empty() {
        match status {
            ListStatus::All => lines.push(format!("No tasks. [{}]", location)),
            ListStatus::Pending => lines.push(format!("No pending tasks. [{}]", location)),
            ListStatus::Completed => lines.push(format!("No completed tasks. [{}]", location)),
        }
    }

    let summary = match status {
        ListStatus::All => format!("{}/{} done [{}]", completed, total, location),
        ListStatus::Pending => format!("{} pending / {} total [{}]", pending, total, location),
        ListStatus::Completed => {
            format!("{} completed / {} total [{}]", completed, total, location)
        }
    };
    lines.push(format!("---\n{}", summary));

    Ok(lines.join("\n"))
}

fn tool_toggle(arguments: &Value) -> Result<String, String> {
    let number = parse_nonzero_number_argument(arguments)?;
    let (text, completed) = service::toggle_task(number).map_err(|e| e.0)?;

    if completed {
        Ok(format!("Completed: {}", text))
    } else {
        Ok(format!("Uncompleted: {}", text))
    }
}

fn tool_delete(arguments: &Value) -> Result<String, String> {
    let number = parse_nonzero_number_argument(arguments)?;
    let text = service::delete_task(number).map_err(|e| e.0)?;
    Ok(format!("Deleted: {}", text))
}

fn tool_delete_multiple(arguments: &Value) -> Result<String, String> {
    let numbers = parse_number_list_argument(arguments, "numbers")?;
    let count = service::delete_multiple(&numbers).map_err(|e| e.0)?;
    Ok(format!("Deleted {} task(s).", count))
}

fn tool_init() -> Result<String, String> {
    let path = storage::init_local().map_err(|e| e.to_string())?;
    Ok(format!("Initialized local: {}", path.display()))
}

fn tool_clear() -> Result<String, String> {
    let count = service::clear_tasks().map_err(|e| e.0)?;
    if count == 0 {
        Ok("No tasks to clear.".to_string())
    } else {
        Ok(format!("Cleared {} task(s).", count))
    }
}

fn tool_edit(arguments: &Value) -> Result<String, String> {
    let number = parse_nonzero_number_argument(arguments)?;

    let text = arguments
        .get("text")
        .and_then(|v| v.as_str())
        .ok_or("Missing 'text' argument")?;

    let old_text = service::edit_task(number, text).map_err(|e| e.0)?;
    Ok(format!("Edited: \"{}\" -> \"{}\"", old_text, text))
}

fn tool_toggle_important(arguments: &Value) -> Result<String, String> {
    let number = parse_nonzero_number_argument(arguments)?;
    let (text, important) = service::toggle_important(number).map_err(|e| e.0)?;

    if important {
        Ok(format!("Marked important: {}", text))
    } else {
        Ok(format!("Unmarked important: {}", text))
    }
}

fn tool_toggle_multiple(arguments: &Value) -> Result<String, String> {
    let numbers = parse_number_list_argument(arguments, "numbers")?;
    let results = service::toggle_multiple(&numbers).map_err(|e| e.0)?;
    Ok(format!("Toggled {} task(s).", results.len()))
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

    let applied = service::apply_priority_order(&ordered_numbers).map_err(|e| e.0)?;

    Ok(format!(
        "Applied priority order to {} task(s). Completed tasks kept at end.",
        applied
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::StorageGuard;
    use serde_json::json;

    #[test]
    fn apply_priority_order_keeps_completed_at_end() {
        let _guard = StorageGuard::new("mcp-prio");
        // A(incomplete), B(complete), C(incomplete), D(incomplete)
        tool_add(&json!({ "text": "A" })).expect("add");
        tool_add(&json!({ "text": "B" })).expect("add");
        tool_toggle(&json!({ "number": 2 })).expect("toggle");
        tool_add(&json!({ "text": "C" })).expect("add");
        tool_add(&json!({ "text": "D" })).expect("add");

        let result = tool_apply_priority_order(&json!({ "ordered_numbers": [4, 1] }))
            .expect("should reorder");
        assert!(result.contains("Applied priority order to 2 task(s)."));

        let (todos, _) = storage::load_todos().expect("load");
        let texts: Vec<&str> = todos.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(texts, vec!["D", "A", "C", "B"]);
        assert!(todos.last().expect("has element").completed);
    }

    #[test]
    fn apply_priority_order_rejects_duplicate_numbers() {
        let _guard = StorageGuard::new("mcp-prio-dup");
        tool_add(&json!({ "text": "A" })).expect("add");
        tool_add(&json!({ "text": "B" })).expect("add");
        let err = tool_apply_priority_order(&json!({ "ordered_numbers": [1, 1] }))
            .expect_err("should fail");
        assert!(err.contains("Duplicate"));
    }

    #[test]
    fn apply_priority_order_rejects_out_of_range() {
        let _guard = StorageGuard::new("mcp-prio-range");
        tool_add(&json!({ "text": "A" })).expect("add");
        tool_add(&json!({ "text": "B" })).expect("add");
        let err = tool_apply_priority_order(&json!({ "ordered_numbers": [3] }))
            .expect_err("should fail");
        assert!(err.contains("not found"));
    }

    #[test]
    fn mcp_tools_happy_path_flow() {
        let _guard = StorageGuard::new("mcp");

        let add_a = tool_add(&json!({ "text": "A task" })).expect("add should succeed");
        assert!(add_a.contains("Added task"));
        let add_b = tool_add(&json!({ "text": "B task" })).expect("add should succeed");
        assert!(add_b.contains("Added task"));

        let list_before = tool_list(&Value::Null).expect("list should succeed");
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

        let list_after = tool_list(&Value::Null).expect("list should succeed");
        assert!(list_after.contains("1: [ ] [!] B task updated"));
        assert!(!list_after.contains("A task"));

        let cleared = tool_clear().expect("clear should succeed");
        assert!(cleared.contains("Cleared 1 task(s)."));
        let empty = tool_list(&Value::Null).expect("list should succeed");
        assert!(empty.contains("No tasks."));
    }

    #[test]
    fn tool_apply_priority_order_accepts_empty_array_as_noop() {
        let _guard = StorageGuard::new("mcp");

        tool_add(&json!({ "text": "A task" })).expect("add should succeed");
        tool_add(&json!({ "text": "B task" })).expect("add should succeed");

        let before = tool_list(&Value::Null).expect("list should succeed");
        let noop = tool_apply_priority_order(&json!({ "ordered_numbers": [] }))
            .expect("priority order should succeed");
        let after = tool_list(&Value::Null).expect("list should succeed");

        assert!(noop.contains("Applied priority order to 0 task(s)."));
        assert_eq!(before, after);
    }

    #[test]
    fn tool_delete_multiple_removes_requested_tasks_atomically() {
        let _guard = StorageGuard::new("mcp");
        tool_add(&json!({ "text": "A task" })).expect("add should succeed");
        tool_add(&json!({ "text": "B task" })).expect("add should succeed");
        tool_add(&json!({ "text": "C task" })).expect("add should succeed");

        let result = tool_delete_multiple(&json!({ "numbers": [2, 3] })).expect("delete multiple");
        assert_eq!(result, "Deleted 2 task(s).");

        let list = tool_list(&Value::Null).expect("list should succeed");
        assert!(list.contains("1: [ ] A task"));
        assert!(!list.contains("B task"));
        assert!(!list.contains("C task"));
    }

    #[test]
    fn tool_delete_multiple_keeps_data_unchanged_on_invalid_input() {
        let _guard = StorageGuard::new("mcp");
        tool_add(&json!({ "text": "A task" })).expect("add should succeed");
        tool_add(&json!({ "text": "B task" })).expect("add should succeed");

        let before = tool_list(&Value::Null).expect("list should succeed");
        let err = tool_delete_multiple(&json!({ "numbers": [1, 99] })).expect_err("should fail");
        assert!(err.contains("Task 99 not found"));
        let after = tool_list(&Value::Null).expect("list should succeed");
        assert_eq!(before, after);
    }

    #[test]
    fn tool_toggle_multiple_toggles_targets() {
        let _guard = StorageGuard::new("mcp");
        tool_add(&json!({ "text": "A task" })).expect("add should succeed");
        tool_add(&json!({ "text": "B task" })).expect("add should succeed");
        tool_add(&json!({ "text": "C task" })).expect("add should succeed");

        let result = tool_toggle_multiple(&json!({ "numbers": [1, 3] })).expect("toggle multiple");
        assert_eq!(result, "Toggled 2 task(s).");

        let list = tool_list(&Value::Null).expect("list should succeed");
        assert!(list.contains("1: [x] A task"));
        assert!(list.contains("2: [ ] B task"));
        assert!(list.contains("3: [x] C task"));
    }

    #[test]
    fn tool_delete_multiple_accepts_empty_array_as_noop() {
        let _guard = StorageGuard::new("mcp");
        tool_add(&json!({ "text": "A task" })).expect("add should succeed");

        let before = tool_list(&Value::Null).expect("list should succeed");
        let result = tool_delete_multiple(&json!({ "numbers": [] })).expect("delete multiple");
        let after = tool_list(&Value::Null).expect("list should succeed");

        assert_eq!(result, "Deleted 0 task(s).");
        assert_eq!(before, after);
    }

    #[test]
    fn tool_toggle_multiple_accepts_empty_array_as_noop() {
        let _guard = StorageGuard::new("mcp");
        tool_add(&json!({ "text": "A task" })).expect("add should succeed");

        let before = tool_list(&Value::Null).expect("list should succeed");
        let result = tool_toggle_multiple(&json!({ "numbers": [] })).expect("toggle multiple");
        let after = tool_list(&Value::Null).expect("list should succeed");

        assert_eq!(result, "Toggled 0 task(s).");
        assert_eq!(before, after);
    }

    #[test]
    fn parse_nonzero_number_rejects_negative() {
        let err = parse_nonzero_number_argument(&json!({ "number": -1 })).unwrap_err();
        assert!(err.contains("positive integer"));
    }

    #[test]
    fn tool_list_supports_pending_and_completed_filters() {
        let _guard = StorageGuard::new("mcp");
        tool_add(&json!({ "text": "A task" })).expect("add should succeed");
        tool_add(&json!({ "text": "B task" })).expect("add should succeed");
        tool_add(&json!({ "text": "C task" })).expect("add should succeed");
        tool_toggle(&json!({ "number": 2 })).expect("toggle should succeed");

        let pending = tool_list(&json!({ "status": "pending" })).expect("pending list");
        assert!(pending.contains("1: [ ] A task"));
        assert!(pending.contains("3: [ ] C task"));
        assert!(!pending.contains("2: [x] B task"));
        assert!(pending.contains("2 pending / 3 total"));

        let completed = tool_list(&json!({ "status": "completed" })).expect("completed list");
        assert!(completed.contains("2: [x] B task"));
        assert!(!completed.contains("1: [ ] A task"));
        assert!(completed.contains("1 completed / 3 total"));
    }
}
