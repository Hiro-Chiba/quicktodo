# quicktodo

[![CI](https://github.com/Hiro-Chiba/quicktodo/actions/workflows/ci.yml/badge.svg)](https://github.com/Hiro-Chiba/quicktodo/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![MSRV](https://img.shields.io/badge/MSRV-1.91-blue.svg)](Cargo.toml)

**A small todo list that stays in your terminal.**

![Completing, reopening, adding, prioritizing, reordering, editing, filtering, deleting, and restoring tasks](assets/demo.gif)

Keyboard controls, a plain Markdown file, and an MCP server, so you and your AI agent can share one list.

[日本語](README_ja.md) · [User guide](docs/usage.md) · [Changelog](CHANGELOG.md)

## Install

Requires Rust 1.91 or later.

```bash
cargo install --locked --git https://github.com/Hiro-Chiba/quicktodo
```

It runs on macOS, Linux, and Windows. Add `--no-default-features` to leave out file watching. Changes made elsewhere then appear after restarting the TUI.

## Usage

Run `quicktodo` to open the list.

| Key | Action |
| --- | --- |
| `j` / `k` or arrows | Select a task |
| `a` / `e` | Add or edit |
| `Enter` | Complete or reopen |
| `!` | Mark as important |
| `J` / `K` | Reorder |
| `Tab` | Switch between all and pending tasks |
| `d` / `u` | Delete, or undo the latest deletion |
| `v` | Read the full text |
| `?` | Show every control |
| `q` | Quit |

You can also select tasks with the mouse and drag them to reorder. Every change is saved immediately.

<details>
<summary>Full text and the list of every control</summary>

![Reading a long task in full, then opening the help](assets/details.gif)

</details>

The same list works from the shell.

```bash
quicktodo add "Write docs"
quicktodo list
quicktodo done 1
quicktodo delete 1
quicktodo clear             # Delete all, with confirmation
```

<details>
<summary>Shell commands in action</summary>

![Adding, completing, deleting, and listing tasks from the shell](assets/cli.gif)

</details>

## Share it with an AI agent

`quicktodo mcp` runs a stdio MCP server. Tasks added by an agent appear in a list that is already open.

![Three tasks sent through MCP appearing in an open list](assets/mcp.gif)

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

The client can add, list, edit, complete, delete, and reorder tasks. See [every tool](docs/usage.md#mcp-tools). Start the server in your project directory to use that project's list.

## Where tasks live

Tasks are stored in `~/.quicktodo/todos.md`. Run `quicktodo init` to give the current directory its own list in `./.quicktodo/todos.md`, and `quicktodo path` to see which file is in use. Parent directories are not searched.

```markdown
- [ ] [!] Record a quick demo
- [x] Ship something small
```

You can edit the file by hand, with a few limits.

- Only checkbox lines are kept. Other text is removed on the next save.
- Task numbers are list positions, so they change after deleting or reordering.
- quicktodo processes coordinate their writes, but other editors do not. Avoid saving from both at the same moment.
- Symbolic links inside a project are refused, so a cloned repository cannot redirect your writes. To keep your global list elsewhere, link the `~/.quicktodo` directory.

## Contributing

Bug fixes and improvements to data safety and compatibility are welcome. Open an [issue](https://github.com/Hiro-Chiba/quicktodo/issues) or send a [pull request](https://github.com/Hiro-Chiba/quicktodo/pulls). The core is kept small on purpose, so please open an issue before adding a new command.

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked
python3 tests/terminal_e2e.py --binary target/debug/quicktodo
cargo test --locked --no-default-features
cargo audit
```

See [architecture](docs/architecture.md) for the design and what CI covers, [releasing](docs/releasing.md) for releases, and [demo recordings](assets/README.md) for the clips above.

[MIT license](LICENSE)
