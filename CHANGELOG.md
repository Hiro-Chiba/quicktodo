# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Optional file watching, disabled with `--no-default-features`.
- Manual CI checks and tagged releases with binaries and checksums.

### Changed

- Reduced idle work and rendering allocations.
- Updated dependencies to resolve reported RustSec advisories.
- Require Rust 1.90 or later.
- Simplified bilingual READMEs and consolidated maintenance documentation.

### Fixed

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
- MCP server mode (`tui-todo mcp`) for AI tool integration
- Local-first storage strategy (`./.tui-todo/todos.md` with home fallback)
