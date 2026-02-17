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

    match cli.command {
        Some(Command::Mcp) => mcp::run(),
        Some(command) => cli::run_command(command),
        None => tui::run(),
    }
}
