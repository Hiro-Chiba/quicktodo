# tui-todo

[![CI](https://github.com/Hiro-Chiba/tui-todo/actions/workflows/ci.yml/badge.svg)](https://github.com/Hiro-Chiba/tui-todo/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

[日本語](./README.ja.md)

A small terminal task manager with a TUI, CLI, and MCP server. Tasks stay in a local Markdown file. No account, database, or background service is required.

## Project Status

Feature-complete for the minimal core scope.  
New features are generally frozen; focus is on bug fixes, safety, and documentation quality.

## Installation

Requires Rust 1.90 or later. CI covers Linux, macOS, and Windows.

Install from source.

```bash
git clone https://github.com/Hiro-Chiba/tui-todo.git
cd tui-todo
cargo install --locked --path .
```

For fewer dependencies, add `--no-default-features` when installing. This disables automatic reload of external edits; restart the TUI to load them.

## Usage

### TUI Mode

```bash
tui-todo
```

| Key | Action |
|-----|--------|
| `j` / `↓` | Move down |
| `k` / `↑` | Move up |
| `a` | Add task |
| `e` | Edit task |
| `J` / `K` | Move task down / up |
| `d` | Delete |
| `!` | Toggle important (red for active, muted when completed) |
| `v` | View detail |
| `Enter` | Toggle complete |
| `q` / `Ctrl+C` | Quit |

While adding or editing, `Enter` saves and `Esc` cancels. Deletion is saved immediately and has no undo.

Visual rule: completed tasks always stay dim (including `!` tasks), and selecting a row does not override that row color.

### CLI Mode

```bash
tui-todo add "task name"   # Add
tui-todo list              # List
tui-todo done 1            # Complete (by number)
tui-todo delete 1          # Delete (by number)
tui-todo clear             # Clear all (with confirmation)
tui-todo clear -f          # Clear all (force)
tui-todo init              # Initialize local
tui-todo path              # Show save location
```

## Save Location

- **Local (priority)**: `./.tui-todo/todos.md` (created with `init`)
- **Global (fallback)**: `~/.tui-todo/todos.md`

```bash
# For per-project management
cd ~/my-project
tui-todo init
```

The working directory selects local storage; parent directories are not searched. Use `path` to check the selected file. Task numbers are current, one-based list positions and change after deletion or reordering.

Storage uses `- [ ] task` / `- [x] completed task`. Treat it as a dedicated task file. Headings and other prose from a general Markdown document are not preserved when saving.

File locks coordinate writes between tui-todo processes. External editors may ignore these locks; avoid editing the file while another process is saving.

## AI Integration (MCP)

### Claude Code

Create `.mcp.json` in project root:

```json
{
  "mcpServers": {
    "tui-todo": {
      "command": "tui-todo",
      "args": ["mcp"]
    }
  }
}
```

### Codex

Add via CLI:

```bash
codex mcp add tui-todo -- tui-todo mcp
```

Or add to `~/.codex/config.toml`:

```toml
[mcp_servers.tui-todo]
command = "tui-todo"
args = ["mcp"]
```

### MCP Tools

| Tool | Description |
|------|-------------|
| `tui_todo_add` | Add task |
| `tui_todo_list` | List tasks (`status`: `all`/`pending`/`completed`) |
| `tui_todo_toggle` | Toggle complete |
| `tui_todo_delete` | Delete task |
| `tui_todo_toggle_multiple` | Toggle complete for multiple tasks |
| `tui_todo_delete_multiple` | Delete multiple tasks (atomic) |
| `tui_todo_clear` | Clear all |
| `tui_todo_init` | Initialize local |
| `tui_todo_edit` | Edit task text |
| `tui_todo_toggle_important` | Toggle important flag |
| `tui_todo_apply_priority_order` | Apply AI priority order (completed tasks stay at end) |

### Examples

```
"Add bug fix to tasks" → tui_todo_add
"Show task list" → tui_todo_list
"Show pending tasks only" → tui_todo_list({"status":"pending"})
"Toggle #1 between done and pending" → tui_todo_toggle
"Mark #3, #11, #12 as done/undone" → tui_todo_toggle_multiple
"Delete #17, #18, #19 together" → tui_todo_delete_multiple
"Clear all tasks" → tui_todo_clear
"Mark #2 as important" → tui_todo_toggle_important
"Apply priority order [3,1,2]" → tui_todo_apply_priority_order
```

## Development

CI runs manually through GitHub Actions. Run the local checks before pushing to the default branch.

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked
cargo test --locked --no-default-features  # Build without watch feature
```

The `watch` feature (file change monitoring via `notify`) is enabled by default. Use `--no-default-features` to build without it.

## Release

- [Release Guide](docs/RELEASE_GUIDE.md)
- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)
- [Minimal Policy](MINIMAL_POLICY.md)

## License

MIT
