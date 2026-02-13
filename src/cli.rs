use clap::{Parser, Subcommand};

use crate::storage;
use crate::todo::Todo;

#[derive(Parser)]
#[command(name = "tui-todo")]
#[command(about = "Terminal-based task manager with TUI and CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Initialize local .tui-todo/ in current directory
    Init,
    /// Show current storage path
    Path,
    /// Add a new task
    Add {
        /// Task text
        text: String,
    },
    /// List all tasks
    List,
    /// Mark a task as done
    Done {
        /// Task number (1-indexed)
        number: usize,
    },
    /// Delete a task
    Delete {
        /// Task number (1-indexed)
        number: usize,
    },
    /// Delete all tasks
    Clear {
        /// Skip confirmation
        #[arg(short, long)]
        force: bool,
    },
    /// Start MCP server (for Claude Code integration)
    Mcp,
}

pub fn run_command(command: Command) -> anyhow::Result<()> {
    match command {
        Command::Init => init_local(),
        Command::Path => show_path(),
        Command::Add { text } => add_task(&text),
        Command::List => list_tasks(),
        Command::Done { number } => mark_done(number),
        Command::Delete { number } => delete_task(number),
        Command::Clear { force } => clear_tasks(force),
        Command::Mcp => unreachable!("Mcp is handled in main.rs"),
    }
}

fn init_local() -> anyhow::Result<()> {
    let path = storage::init_local()?;
    println!("Initialized: {}", path.display());
    Ok(())
}

fn show_path() -> anyhow::Result<()> {
    let path = storage::get_storage_path()?;
    println!("{}", path.display());
    Ok(())
}

fn add_task(text: &str) -> anyhow::Result<()> {
    let (mut todos, mtime) = storage::load_todos_with_timestamp()?;
    todos.push(Todo::new(text.to_string()));

    // 競合チェック
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = storage::get_modified_time() {
            if current_mtime > last_mtime {
                anyhow::bail!("File was modified by another process. Please retry.");
            }
        }
    }

    storage::save_todos(&todos)?;
    println!("Added: {}", text);
    Ok(())
}

fn list_tasks() -> anyhow::Result<()> {
    let todos = storage::load_todos()?;

    if todos.is_empty() {
        println!("No tasks.");
        return Ok(());
    }

    for (i, todo) in todos.iter().enumerate() {
        let checkbox = if todo.completed { "[x]" } else { "[ ]" };
        println!("{}: {} {}", i + 1, checkbox, todo.text);
    }
    Ok(())
}

fn mark_done(number: usize) -> anyhow::Result<()> {
    if number == 0 {
        anyhow::bail!("Task number must be >= 1");
    }

    let (mut todos, mtime) = storage::load_todos_with_timestamp()?;
    let index = number - 1;

    if index >= todos.len() {
        anyhow::bail!("Task {} not found (total: {})", number, todos.len());
    }

    todos[index].completed = true;

    // 競合チェック
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = storage::get_modified_time() {
            if current_mtime > last_mtime {
                anyhow::bail!("File was modified by another process. Please retry.");
            }
        }
    }

    storage::save_todos(&todos)?;
    println!("Done: {}", todos[index].text);
    Ok(())
}

fn delete_task(number: usize) -> anyhow::Result<()> {
    if number == 0 {
        anyhow::bail!("Task number must be >= 1");
    }

    let (mut todos, mtime) = storage::load_todos_with_timestamp()?;
    let index = number - 1;

    if index >= todos.len() {
        anyhow::bail!("Task {} not found (total: {})", number, todos.len());
    }

    let removed = todos.remove(index);

    // 競合チェック
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = storage::get_modified_time() {
            if current_mtime > last_mtime {
                anyhow::bail!("File was modified by another process. Please retry.");
            }
        }
    }

    storage::save_todos(&todos)?;
    println!("Deleted: {}", removed.text);
    Ok(())
}

fn clear_tasks(force: bool) -> anyhow::Result<()> {
    let (todos, mtime) = storage::load_todos_with_timestamp()?;
    let count = todos.len();

    if count == 0 {
        println!("No tasks to clear.");
        return Ok(());
    }

    // 確認プロンプト（--force でスキップ）
    if !force {
        print!("Delete all {} task(s)? [y/N] ", count);
        std::io::Write::flush(&mut std::io::stdout())?;

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;

        if !input.trim().eq_ignore_ascii_case("y") {
            println!("Cancelled.");
            return Ok(());
        }
    }

    // 競合チェック
    if let Some(last_mtime) = mtime {
        if let Ok(Some(current_mtime)) = storage::get_modified_time() {
            if current_mtime > last_mtime {
                anyhow::bail!("File was modified by another process. Please retry.");
            }
        }
    }

    storage::save_todos(&[])?;
    println!("Cleared {} task(s).", count);
    Ok(())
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
                "tui-todo-cli-unit-{}-{}",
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

    #[test]
    fn done_rejects_zero_index() {
        let _guard = StorageGuard::new();
        let result = run_command(Command::Done { number: 0 });
        assert!(result.is_err());
    }

    #[test]
    fn delete_rejects_zero_index() {
        let _guard = StorageGuard::new();
        let result = run_command(Command::Delete { number: 0 });
        assert!(result.is_err());
    }

    #[test]
    fn add_and_list_persist_tasks() {
        let _guard = StorageGuard::new();

        run_command(Command::Add {
            text: "task one".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Add {
            text: "task two".to_string(),
        })
        .expect("add should succeed");

        let todos = storage::load_todos().expect("load should succeed");
        assert_eq!(todos.len(), 2);
        assert_eq!(todos[0].text, "task one");
        assert_eq!(todos[1].text, "task two");
    }

    #[test]
    fn done_marks_task_as_completed() {
        let _guard = StorageGuard::new();

        run_command(Command::Add {
            text: "task one".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Done { number: 1 }).expect("done should succeed");

        let todos = storage::load_todos().expect("load should succeed");
        assert_eq!(todos.len(), 1);
        assert!(todos[0].completed);
    }

    #[test]
    fn delete_removes_selected_task() {
        let _guard = StorageGuard::new();

        run_command(Command::Add {
            text: "task one".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Add {
            text: "task two".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Delete { number: 1 }).expect("delete should succeed");

        let todos = storage::load_todos().expect("load should succeed");
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].text, "task two");
    }

    #[test]
    fn clear_force_removes_all_tasks() {
        let _guard = StorageGuard::new();

        run_command(Command::Add {
            text: "task one".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Add {
            text: "task two".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Clear { force: true }).expect("clear should succeed");

        let todos = storage::load_todos().expect("load should succeed");
        assert!(todos.is_empty());
    }
}
