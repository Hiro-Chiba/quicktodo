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
| `Enter` / `Space` | Toggle complete |
| `q` / `Ctrl+C` | Quit |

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
| `tui_todo_list` | List tasks |
| `tui_todo_toggle` | Toggle complete |
| `tui_todo_delete` | Delete task |
| `tui_todo_clear` | Clear all |
| `tui_todo_init` | Initialize local |
| `tui_todo_edit` | Edit task text |

### Examples

```
"Add bug fix to tasks" → tui_todo_add
"Show task list" → tui_todo_list
"Mark #1 as done" → tui_todo_toggle
"Clear all tasks" → tui_todo_clear
```

## Development

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

## Release

- [Release Guide](docs/RELEASE_GUIDE.md)
- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)
- [Minimal Policy](MINIMAL_POLICY.md)

## License

MIT
