# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- GitHub Actions CI workflow (`fmt`, `clippy`, `test`, `build`)
- GitHub tag release workflow for multi-platform binaries and checksums
- Public release docs: `CONTRIBUTING.md`, `docs/RELEASE_GUIDE.md`
- Initial automated tests for storage parsing/serialization and CLI guards
- Minimal scope policy docs: `MINIMAL_POLICY.md`, `MINIMAL_POLICY_ja.md`
- Dependabot config for Cargo and GitHub Actions updates

### Changed
- Cargo package metadata improved (`authors`, `homepage`, `documentation`, `readme`)
- README (English/Japanese) updated with development and release information
- CONTRIBUTING (English/Japanese) now explicitly enforces minimal-scope contribution rules
- CI expanded with OS/Rust matrix build+test, docs check, and security audit
- `rust-version` set to `1.90.0` in `Cargo.toml`

## [0.1.0] - 2026-02-13

### Added
- Terminal TUI for managing todos
- CLI commands: `add`, `list`, `done`, `delete`, `clear`, `init`, `path`
- MCP server mode (`tui-todo mcp`) for AI tool integration
- Local-first storage strategy (`./.tui-todo/todos.md` with home fallback)
