# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Service layer `service.rs` for shared business logic across CLI/MCP
- MCP tool implementations split into `mcp/tools.rs`
- `watch` feature flag (notify dependencies are now conditional)
- MCP JSON request size limit (1MB)
- Doc comments on all public functions
- GitHub Actions CI workflow (`fmt`, `clippy`, `test`, `build`)
- GitHub tag release workflow for multi-platform binaries and checksums
- Public release docs: `CONTRIBUTING.md`, `docs/RELEASE_GUIDE.md`
- Initial automated tests for storage parsing/serialization and CLI guards
- Minimal scope policy docs: `MINIMAL_POLICY.md`, `MINIMAL_POLICY_ja.md`
- Dependabot config for Cargo and GitHub Actions updates

### Changed
- Updated anyhow and Ratatui patch releases to remove RustSec advisories from the lockfile.
- `toggle_task`/`toggle_important`/`toggle_multiple` closures now return values instead of accessing outer array (panic prevention)
- `App::new()` error handling changed from `unwrap_or_default` to explicit match
- UI drawing allocation reduced (`truncate_middle`, `render_chip`, title generation)
- Magic numbers replaced with named constants
- Validation logic deduplicated between CLI and MCP
- Save operation uses atomic write (temp file + rename)
- Cargo package metadata improved (`authors`, `homepage`, `documentation`, `readme`)
- README (English/Japanese) updated with development and release information
- CONTRIBUTING (English/Japanese) now explicitly enforces minimal-scope contribution rules
- CI expanded with OS/Rust matrix build+test, docs check, and security audit
- `rust-version` set to `1.90.0` in `Cargo.toml`

### Fixed
- Concurrent CLI/MCP writes now use a shared file lock and unique temporary files; confirmed clears reject intervening changes.
- CLI `done` remains completed when repeated, `list` shows importance, and `--version` reports the package version.
- MCP local initialization updates the selected storage path within the same process; oversized requests are bounded while reading.
- External reloads preserve active edits and conflict dialogs; terminal cleanup also runs after startup failures.
- Long Unicode input keeps the cursor visible; bracketed paste is handled as text and modified shortcuts no longer trigger task actions.
- Markdown round trips preserve literal importance markers, leading backslashes, and trailing spaces.
- Potential panic in `toggle_task`/`toggle_important`/`toggle_multiple` from array access outside closure

## [0.1.0] - 2026-02-13

### Added
- Terminal TUI for managing todos
- CLI commands: `add`, `list`, `done`, `delete`, `clear`, `init`, `path`
- MCP server mode (`tui-todo mcp`) for AI tool integration
- Local-first storage strategy (`./.tui-todo/todos.md` with home fallback)
