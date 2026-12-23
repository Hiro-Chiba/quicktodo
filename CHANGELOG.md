# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Show operation feedback after successful saves, keeping errors and conflicts visible.
- Restore the latest deleted task with `u`.
- Switch between all and pending tasks with `Tab`, preserving hidden completed positions when reordering.
- Cursor movement and insertion/deletion within task input, with horizontal scrolling.
- Scrollable `?` help with the full keyboard and mouse reference.
- Optional file watching, disabled with `--no-default-features`.
- CI checks and tagged releases with binaries and checksums.
- A terminal test that drives the real TUI.
- User guides in English and Japanese.
- Recorded demos of the TUI, the shell commands, and tasks arriving through MCP.

### Changed

- Rename the project, executable, and MCP server to quicktodo.
- Run CI automatically on Linux, macOS, and Windows, and audit dependencies weekly.
- Keep the task list expanded during normal use, showing input only when adding or editing.
- Replace the dense footer with brief contextual controls.
- Pin development and release builds to Rust 1.100.1.
- Format only visible TUI rows and buffer CLI/MCP output.
- Remove the debouncer dependency and coalesce watcher notifications into a bounded queue.
- Skip unchanged saves and reduce allocations during loading and priority reordering.
- Use size-oriented release optimization and full LTO; omit CLI color and typo suggestions.
- Updated Cargo dependencies, including notify 9, dirs 7, and clap 4.6.
- Updated checkout, artifact upload/download, and release Actions to their latest major versions.
- Require Rust 1.91 or later.
- Simplified bilingual READMEs and consolidated maintenance documentation.

### Security

- Update serde_json and rustix past their published advisories.
- Replace control characters read from the task file, so they cannot reach the terminal as escape sequences.
- Refuse a linked `.quicktodo` directory or lock file in a project, so a cloned repository cannot redirect writes outside it.

### Fixed

- Keep tasks written with `*` or `+` bullets instead of dropping them on save.
- Refuse to save over a symbolic link instead of silently replacing it.
- Never overwrite a task file that could not be read.
- Exit cleanly when a pipe closes early, as in `quicktodo list | head`.
- Allow scrolling long task details to the end, including Japanese text and resized terminals.
- Concurrent writes and changes during deletion confirmation no longer silently overwrite tasks.
- Repeated CLI `done` keeps tasks completed; `list` shows importance and `--version` works.
- MCP initialization switches storage correctly, and requests are bounded and validated while reading.
- External reloads preserve active edits and conflict dialogs.
- Terminal state is restored after startup errors; long Unicode input and pasted text display correctly.
- Markdown round trips preserve literal importance markers, backslashes, and trailing spaces.

## [0.1.0] - 2026-02-13

### Added

- Terminal TUI for managing todos
- CLI commands: `add`, `list`, `done`, `delete`, `clear`, `init`, `path`
- MCP server mode (`quicktodo mcp`) for AI tool integration
- Local-first storage strategy (`./.quicktodo/todos.md` with home fallback)
