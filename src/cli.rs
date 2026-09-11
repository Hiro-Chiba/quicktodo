use std::io::{self, BufWriter, Write};

use clap::{Parser, Subcommand};

use crate::service;
use crate::storage;

#[derive(Parser)]
#[command(name = "quicktodo", version)]
#[command(about = "Terminal-based task manager with TUI and CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Initialize local .quicktodo/ in current directory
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
        Command::Mcp => anyhow::bail!("Mcp command should be handled in main.rs"),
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
    service::add_task(text)?;
    println!("Added: {}", text);
    Ok(())
}

fn list_tasks() -> anyhow::Result<()> {
    let todos = storage::load_todos()?.0;

    if todos.is_empty() {
        println!("No tasks.");
        return Ok(());
    }

    let mut output = BufWriter::new(io::stdout().lock());
    for (i, todo) in todos.iter().enumerate() {
        let checkbox = if todo.completed { "[x]" } else { "[ ]" };
        let important = if todo.important { "[!] " } else { "" };
        writeln!(output, "{}: {} {}{}", i + 1, checkbox, important, todo.text)?;
    }
    output.flush()?;
    Ok(())
}

fn mark_done(number: usize) -> anyhow::Result<()> {
    let (text, _) = service::complete_task(number)?;
    println!("Done: {}", text);
    Ok(())
}

fn delete_task(number: usize) -> anyhow::Result<()> {
    let text = service::delete_task(number)?;
    println!("Deleted: {}", text);
    Ok(())
}

fn clear_tasks(force: bool) -> anyhow::Result<()> {
    // 確認プロンプト（--force でスキップ）はCLI固有のため残す
    let mut confirmed_mtime = None;
    if !force {
        let (todos, mtime) = storage::load_todos()?;
        let count = todos.len();

        if count == 0 {
            println!("No tasks to clear.");
            return Ok(());
        }

        print!("Delete all {} task(s)? [y/N] ", count);
        std::io::Write::flush(&mut std::io::stdout())?;

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;

        if !input.trim().eq_ignore_ascii_case("y") {
            println!("Cancelled.");
            return Ok(());
        }
        confirmed_mtime = Some(mtime);
    }

    let count = match confirmed_mtime {
        Some(mtime) => service::clear_tasks_if_unchanged(&mtime)?,
        None => service::clear_tasks()?,
    };
    if count == 0 {
        println!("No tasks to clear.");
    } else {
        println!("Cleared {} task(s).", count);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use storage::StorageGuard;

    #[test]
    fn done_rejects_zero_index() {
        let _guard = StorageGuard::new("cli-done-zero");
        let result = run_command(Command::Done { number: 0 });
        assert!(result.is_err());
    }

    #[test]
    fn delete_rejects_zero_index() {
        let _guard = StorageGuard::new("cli-del-zero");
        let result = run_command(Command::Delete { number: 0 });
        assert!(result.is_err());
    }

    #[test]
    fn add_and_list_persist_tasks() {
        let _guard = StorageGuard::new("cli-add-list");

        run_command(Command::Add {
            text: "task one".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Add {
            text: "task two".to_string(),
        })
        .expect("add should succeed");

        let todos = storage::load_todos()
            .map(|(t, _)| t)
            .expect("load should succeed");
        assert_eq!(todos.len(), 2);
        assert_eq!(todos[0].text, "task one");
        assert_eq!(todos[1].text, "task two");
    }

    #[test]
    fn done_marks_task_as_completed() {
        let _guard = StorageGuard::new("cli-done");

        run_command(Command::Add {
            text: "task one".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Done { number: 1 }).expect("done should succeed");

        let todos = storage::load_todos()
            .map(|(t, _)| t)
            .expect("load should succeed");
        assert_eq!(todos.len(), 1);
        assert!(todos[0].completed);
    }

    #[test]
    fn delete_removes_selected_task() {
        let _guard = StorageGuard::new("cli-del");

        run_command(Command::Add {
            text: "task one".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Add {
            text: "task two".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Delete { number: 1 }).expect("delete should succeed");

        let todos = storage::load_todos()
            .map(|(t, _)| t)
            .expect("load should succeed");
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].text, "task two");
    }

    #[test]
    fn clear_force_removes_all_tasks() {
        let _guard = StorageGuard::new("cli-clear");

        run_command(Command::Add {
            text: "task one".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Add {
            text: "task two".to_string(),
        })
        .expect("add should succeed");
        run_command(Command::Clear { force: true }).expect("clear should succeed");

        let todos = storage::load_todos()
            .map(|(t, _)| t)
            .expect("load should succeed");
        assert!(todos.is_empty());
    }
}
