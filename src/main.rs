mod app;
mod cli;
mod storage;
mod todo;
mod tui;
mod ui;
mod watcher;

use clap::Parser;
use cli::Cli;

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(command) => cli::run_command(command),
        None => tui::run(),
    }
}
