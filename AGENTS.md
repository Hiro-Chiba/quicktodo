# quicktodo

## Overview

quicktodo is a small Rust terminal todo list with a TUI, CLI, and MCP server.

## Docs

- [User guide](docs/usage.md) and its [Japanese version](docs/usage_ja.md)
- [Architecture](docs/architecture.md)
- [Releasing](docs/releasing.md)

## Rules

Keep the core feature set small. Prioritize bug fixes, data safety, and compatibility over new commands or configuration. Preserve existing CLI, MCP, and storage behavior when possible. Add dependencies only when existing crates and the standard library are insufficient.

Keep both READMEs brief and put detailed usage in the English and Japanese user guides. Update both languages together. Keep release history in CHANGELOG.md, and design and release details in docs. Update existing documents instead of adding separate policies, plans, or session reports.

Write code comments in English. Run the local checks in README.md before pushing code changes, and merge through pull requests. Test default and no-default-feature builds. Do not publish the crate to crates.io.
