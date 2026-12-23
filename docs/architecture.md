# Architecture

`quicktodo` is a single synchronous Rust executable. Running without a subcommand opens the TUI. CLI commands and the newline-delimited JSON-RPC MCP server use the same task storage. There is no database, network client, or runtime daemon.

## Code map

| Module | Responsibility |
| --- | --- |
| `main.rs`, `cli.rs` | Command parsing, dispatch, and CLI output |
| `tui.rs`, `ui.rs` | Terminal lifecycle, input events, and rendering |
| `app.rs` | TUI state, selection, editing, and save conflicts |
| `todo.rs` | Task data and limits |
| `service.rs` | Input validation and shared CLI and MCP task operations |
| `storage.rs` | Path selection, Markdown parsing, and file persistence |
| `watcher.rs` | Optional filesystem events for external edits |
| `mcp/mod.rs`, `mcp/tools.rs` | JSON-RPC transport and tool dispatch |

## Storage contract

The current directory's `.quicktodo` directory takes priority over the home directory's `.quicktodo`. Parent directories are not searched. `init` creates local storage and `path` reports the selected file.

Tasks use Markdown checkboxes. An optional `[!]` marker records importance. Literal task text beginning with that marker or a backslash is escaped when saved. This is a dedicated task format, not a general Markdown editor. Saving rewrites the task list and does not preserve arbitrary surrounding prose. Task numbers are one-based list positions rather than permanent identifiers.

The TUI retains its own editable state and checks for external changes before saving. CLI and MCP operations reload tasks before modifying them. Storage owns validation of the file and replacement of its contents. Control characters are replaced while reading, so a file from elsewhere cannot send escape sequences to the terminal. Saving is refused when the task file or its lock is a symbolic link, when a project's `.quicktodo` directory is one, or when the TUI could not read the file. A linked `~/.quicktodo` is allowed because it belongs to the user. File locks coordinate writes between quicktodo processes. These locks are advisory, so external editors do not necessarily respect them; avoid editing the file while another process is saving. Conflict detection uses modification times, so edits preserving the timestamp cannot be detected. Tests cover simultaneous processes, deletion, and external edits.

## Performance and scope

Keep startup synchronous and avoid work unrelated to the selected command. The TUI redraws only when state changes and formats only visible rows. The default `watch` feature enables external-change notifications; builds without default features omit the watcher and its dependencies. Watcher notifications use a one-slot queue rather than a separate debounce thread.

Prefer bounded input, predictable linear task operations, and the existing crates over new infrastructure. Measure representative workloads before making speed or memory claims. The core is intentionally feature-complete. Prefer fixes and compatibility improvements over new commands or configuration.

CLI output and MCP responses are buffered. Unchanged completion, edit, and clear operations skip file replacement. Release builds use size optimization and full LTO. Smaller `opt-level = "z"` builds were rejected because they slowed MCP listing in local measurements.

On macOS arm64 with Rust 1.98, the 2026-09-12 JST measurements reduced the default binary from 1,164,400 to 856,000 bytes. The same 10,000-task, 500-frame render benchmark fell from 1.708 seconds to 80 milliseconds. Reproduce it with `cargo test --release benchmark_large_list_rendering -- --ignored --nocapture`. These are local measurements, not cross-platform guarantees.

## Verification

Run the commands in [README.md](../README.md#contributing). Integration tests run the real binary with isolated storage. `tests/terminal_e2e.py` drives the TUI in a pseudo terminal and checks saved files, live reloads, and terminal cleanup.

CI runs for pull requests and pushes to `main`. It covers lint, tests, documentation, the minimum Rust version, and the dependency audit on Linux, and repeats lint and tests on macOS and Windows. Changes limited to documentation or assets are skipped. The audit also runs every Monday. The release workflow tests every platform again.
