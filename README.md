# tui-todo

[![CI](https://github.com/Hiro-Chiba/tui-todo/actions/workflows/ci.yml/badge.svg)](https://github.com/Hiro-Chiba/tui-todo/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

[日本語](./README.ja.md)

AI-integrated terminal task management TUI (Claude Code / Codex compatible)

## Project Status

Feature-complete for the minimal core scope.  
New features are generally frozen; focus is on bug fixes, safety, and documentation quality.

## Installation

From crates.io:

```bash
cargo install tui-todo
```

From source:

```bash
cargo install --path .
```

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
| `d` | Delete |
| `!` | Toggle important (red for active, muted when completed) |
| `v` | View detail |
| `Enter` | Toggle complete |
| `q` / `Ctrl+C` | Quit |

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
"Mark #1 as done" → tui_todo_toggle
"Mark #3, #11, #12 as done/undone" → tui_todo_toggle_multiple
"Delete #17, #18, #19 together" → tui_todo_delete_multiple
"Clear all tasks" → tui_todo_clear
"Mark #2 as important" → tui_todo_toggle_important
"Apply priority order [3,1,2]" → tui_todo_apply_priority_order
```

## Development

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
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
