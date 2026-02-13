use std::env;
use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::SystemTime;
#[cfg(test)]
use std::{cell::RefCell, thread_local};

use crate::todo::Todo;

#[cfg(test)]
thread_local! {
    static TEST_STORAGE_PATH: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn set_test_storage_path(path: Option<PathBuf>) {
    TEST_STORAGE_PATH.with(|p| *p.borrow_mut() = path);
}

/// ストレージパスを取得（ローカル優先、グローバルフォールバック）
///
/// 1. カレントディレクトリに `.tui-todo/` があればローカル
/// 2. なければ `~/.tui-todo/` をグローバルとして使用
pub fn get_storage_path() -> io::Result<PathBuf> {
    #[cfg(test)]
    if let Some(path) = TEST_STORAGE_PATH.with(|p| p.borrow().clone()) {
        return Ok(path);
    }

    let local_dir = env::current_dir()?.join(".tui-todo");

    // ローカルディレクトリが存在すればローカルを使用
    if local_dir.exists() {
        return Ok(local_dir.join("todos.md"));
    }

    // グローバルにフォールバック
    let home = dirs::home_dir()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Home directory not found"))?;
    Ok(home.join(".tui-todo").join("todos.md"))
}

/// ローカルストレージを初期化（カレントディレクトリに .tui-todo/ を作成）
pub fn init_local() -> io::Result<PathBuf> {
    let local_dir = env::current_dir()?.join(".tui-todo");
    fs::create_dir_all(&local_dir)?;
    #[cfg(unix)]
    fs::set_permissions(&local_dir, fs::Permissions::from_mode(0o700))?;
    Ok(local_dir.join("todos.md"))
}

pub fn get_modified_time() -> io::Result<Option<SystemTime>> {
    let path = get_storage_path()?;
    Ok(fs::metadata(&path).ok().and_then(|m| m.modified().ok()))
}

pub fn load_todos() -> io::Result<Vec<Todo>> {
    let path = get_storage_path()?;

    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(&path)?;
    let todos = parse_markdown(&content);
    Ok(todos)
}

pub fn load_todos_with_timestamp() -> io::Result<(Vec<Todo>, Option<SystemTime>)> {
    let todos = load_todos()?;
    let mtime = get_modified_time()?;
    Ok((todos, mtime))
}

pub fn save_todos(todos: &[Todo]) -> io::Result<()> {
    let path = get_storage_path()?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        #[cfg(unix)]
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
    }

    let content = to_markdown(todos);
    fs::write(&path, content)?;
    #[cfg(unix)]
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    Ok(())
}

pub fn save_todos_with_timestamp(todos: &[Todo]) -> io::Result<Option<SystemTime>> {
    save_todos(todos)?;
    get_modified_time()
}

fn parse_markdown(content: &str) -> Vec<Todo> {
    let mut todos = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim();

        if let Some(rest) = trimmed
            .strip_prefix("- [x] ")
            .or_else(|| trimmed.strip_prefix("- [X] "))
        {
            let (important, text) = parse_importance(rest);
            todos.push(Todo {
                text: text.to_string(),
                completed: true,
                important,
            });
        } else if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
            let (important, text) = parse_importance(rest);
            todos.push(Todo {
                text: text.to_string(),
                completed: false,
                important,
            });
        }
    }

    todos
}

fn parse_importance(text: &str) -> (bool, &str) {
    if let Some(stripped) = text.strip_prefix("[!] ") {
        (true, stripped)
    } else if let Some(stripped) = text.strip_prefix("[!]") {
        (true, stripped.trim_start())
    } else {
        (false, text)
    }
}

fn to_markdown(todos: &[Todo]) -> String {
    let mut lines = Vec::new();
    lines.push("# Todos".to_string());
    lines.push(String::new());

    for todo in todos {
        let checkbox = if todo.completed { "[x]" } else { "[ ]" };
        let important = if todo.important { "[!] " } else { "" };
        lines.push(format!("- {} {}{}", checkbox, important, todo.text));
    }

    lines.push(String::new());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_markdown_reads_checkboxes_only() {
        let content = "\
# Todos

- [ ] write docs
- [x] release prep
not-a-task line
- [X] uppercase done
";

        let todos = parse_markdown(content);

        assert_eq!(todos.len(), 3);
        assert_eq!(todos[0].text, "write docs");
        assert!(!todos[0].completed);
        assert!(!todos[0].important);
        assert_eq!(todos[1].text, "release prep");
        assert!(todos[1].completed);
        assert!(!todos[1].important);
        assert_eq!(todos[2].text, "uppercase done");
        assert!(todos[2].completed);
        assert!(!todos[2].important);
    }

    #[test]
    fn parse_markdown_reads_importance_marker() {
        let content = "\
# Todos

- [ ] [!] urgent bug
- [x] [!] shipped hotfix
- [ ] normal task
";

        let todos = parse_markdown(content);

        assert_eq!(todos.len(), 3);
        assert_eq!(todos[0].text, "urgent bug");
        assert!(!todos[0].completed);
        assert!(todos[0].important);
        assert_eq!(todos[1].text, "shipped hotfix");
        assert!(todos[1].completed);
        assert!(todos[1].important);
        assert_eq!(todos[2].text, "normal task");
        assert!(!todos[2].important);
    }

    #[test]
    fn markdown_roundtrip_preserves_order_and_state() {
        let original = vec![
            Todo {
                text: "task one".to_string(),
                completed: false,
                important: false,
            },
            Todo {
                text: "task two".to_string(),
                completed: true,
                important: true,
            },
        ];

        let markdown = to_markdown(&original);
        let parsed = parse_markdown(&markdown);

        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].text, "task one");
        assert!(!parsed[0].completed);
        assert!(!parsed[0].important);
        assert_eq!(parsed[1].text, "task two");
        assert!(parsed[1].completed);
        assert!(parsed[1].important);
    }
}
