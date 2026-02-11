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
}

pub fn run_command(command: Command) -> anyhow::Result<()> {
    match command {
        Command::Add { text } => add_task(&text),
        Command::List => list_tasks(),
        Command::Done { number } => mark_done(number),
        Command::Delete { number } => delete_task(number),
    }
}

fn add_task(text: &str) -> anyhow::Result<()> {
    let mut todos = storage::load_todos()?;
    todos.push(Todo::new(text.to_string()));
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

    let mut todos = storage::load_todos()?;
    let index = number - 1;

    if index >= todos.len() {
        anyhow::bail!("Task {} not found (total: {})", number, todos.len());
    }

    todos[index].completed = true;
    storage::save_todos(&todos)?;
    println!("Done: {}", todos[index].text);
    Ok(())
}

fn delete_task(number: usize) -> anyhow::Result<()> {
    if number == 0 {
        anyhow::bail!("Task number must be >= 1");
    }

    let mut todos = storage::load_todos()?;
    let index = number - 1;

    if index >= todos.len() {
        anyhow::bail!("Task {} not found (total: {})", number, todos.len());
    }

    let removed = todos.remove(index);
    storage::save_todos(&todos)?;
    println!("Deleted: {}", removed.text);
    Ok(())
}
