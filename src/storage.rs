use std::fs;
use std::io;
use std::path::PathBuf;

use crate::todo::Todo;

pub fn get_storage_path() -> PathBuf {
    let home = dirs::home_dir().expect("Failed to get home directory");
    home.join(".tui-todo").join("todos.md")
}

pub fn load_todos() -> io::Result<Vec<Todo>> {
    let path = get_storage_path();

    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(&path)?;
    let todos = parse_markdown(&content);
    Ok(todos)
}

pub fn save_todos(todos: &[Todo]) -> io::Result<()> {
    let path = get_storage_path();

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let content = to_markdown(todos);
    fs::write(&path, content)?;
    Ok(())
}

fn parse_markdown(content: &str) -> Vec<Todo> {
    let mut todos = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("- [x] ") || trimmed.starts_with("- [X] ") {
            let text = trimmed[6..].to_string();
            todos.push(Todo {
                text,
                completed: true,
            });
        } else if trimmed.starts_with("- [ ] ") {
            let text = trimmed[6..].to_string();
            todos.push(Todo {
                text,
                completed: false,
            });
        }
    }

    todos
}

fn to_markdown(todos: &[Todo]) -> String {
    let mut lines = Vec::new();
    lines.push("# Todos".to_string());
    lines.push(String::new());

    for todo in todos {
        let checkbox = if todo.completed { "[x]" } else { "[ ]" };
        lines.push(format!("- {} {}", checkbox, todo.text));
    }

    lines.push(String::new());
    lines.join("\n")
}
