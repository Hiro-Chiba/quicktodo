# quicktodo

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[日本語](README.ja.md) · [Changelog](CHANGELOG.md)

A small terminal todo list with keyboard controls, Markdown storage, and an MCP server.

<p align="center">
  <img src="assets/demo.gif" alt="quicktodo demo showing task creation, importance, completion, filtering, and undo" width="80%">
</p>

## Installation

Requires Rust 1.90 or later. Supports Linux, macOS, and Windows.

```bash
git clone https://github.com/Hiro-Chiba/quicktodo.git
cd quicktodo
cargo install --locked --path .
```

Add `--no-default-features` to omit file watching and its dependencies. External edits then require restarting the TUI.

## Usage

```bash
quicktodo                  # Open the TUI
quicktodo add "Write docs" # Add a task
quicktodo list             # List tasks
quicktodo done 1           # Mark task 1 completed
quicktodo delete 1         # Delete task 1
quicktodo clear            # Delete all, with confirmation
quicktodo init             # Use local storage in this directory
quicktodo path             # Show the storage path
```

## Keybindings

| Key | Action |
| --- | --- |
| `j/k` or arrows | Select task |
| `a` / `e` | Add / edit |
| `Enter` | Toggle complete |
| `!` | Toggle important |
| `J/K` | Reorder |
| `Tab` | Switch between all and pending tasks |
| `u` | Undo the latest deletion |
| `d` | Delete |
| `v` | View full text |
| `?` | Show all controls |
| `q` / `Ctrl+C` | Quit |

In full-text view (`v`), use up/down or `j/k` to scroll, `Home`/`End` to jump, and `v`, `Esc`, or `q` to close.

The list fills the screen until you add or edit. Press `?` for all controls, scroll with up/down, and close with `?`, `Esc`, or `q`.

While editing, left/right and `Home`/`End` move the cursor, `Backspace`/`Delete` remove text, `Enter` saves, and `Esc` cancels. Long input scrolls with the cursor. Mouse selection and drag reordering are supported. Changes save immediately, with the result shown in the footer. `u` restores the latest deletion until another change or a successful reload.

## Storage

Tasks live in `~/.quicktodo/todos.md`. Run `quicktodo init` to use `./.quicktodo/todos.md` instead. Only the current directory is checked, not its parents. Task numbers are list positions and change after deletion or reordering.

The file uses Markdown checkboxes and an optional `[!]` importance marker. It is a dedicated task file; unrelated prose is discarded on save. Writes are coordinated between quicktodo processes. Avoid editing the file externally while another process saves.

## MCP

Run `quicktodo mcp` as a stdio server. For clients using JSON configuration, add this server entry.

```json
{
  "mcpServers": {
    "quicktodo": {
      "command": "quicktodo",
      "args": ["mcp"]
    }
  }
}
```

The client discovers tools for adding, listing, editing, completing, deleting, and reordering tasks. Start the server in your project directory to use local storage.

## Development

Keep the core small. Contributions should focus on fixes, data safety, and compatibility.

```bash
actionlint
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --no-default-features
cargo audit
```

Development and release builds use Rust 1.98.1 from `rust-toolchain.toml`. Rust 1.90 remains the minimum supported version. Run checks locally before pushing. GitHub Actions CI is manual. The default run checks workflows and shell scripts, formatting, types and lints, tests, documentation, and dependency advisories. Enable `compatibility` when running it to also test macOS, Windows, and Rust 1.90. Install `actionlint` with `shellcheck` and `cargo-audit` for the local checks above. See [architecture](docs/architecture.md) and [releasing](docs/releasing.md) for maintenance details.

## License

MIT
