mod app;
mod cli;
mod mcp;
mod service;
mod storage;
mod todo;
mod tui;
mod ui;
#[cfg(feature = "watch")]
mod watcher;

use clap::Parser;
use cli::{Cli, Command};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let result = match cli.command {
        Some(Command::Mcp) => mcp::run(),
        Some(command) => cli::run_command(command),
        None => tui::run(),
    };
    // `quicktodo list | head` closes the pipe early, which is not a failure.
    result.or_else(|error| match error.downcast_ref::<std::io::Error>() {
        Some(io) if io.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        _ => Err(error),
    })
}
