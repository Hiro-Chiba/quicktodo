# quicktodo

## Overview

quicktodo is a small Rust terminal todo list with a TUI, CLI, and MCP server.

## Docs

- [Architecture](docs/architecture.md)
- [Releasing](docs/releasing.md)

## Rules

Keep the core feature set small. Prioritize bug fixes, data safety, and compatibility over new commands or configuration. Preserve existing CLI, MCP, and storage behavior when possible. Add dependencies only when existing crates and the standard library are insufficient.

Keep usage in the English and Japanese READMEs, release history in CHANGELOG.md, and design and release details in docs. Update existing documents instead of adding separate policies, plans, or session reports.

Run the local checks in README.md before pushing code changes. Test default and no-default-feature builds. GitHub Actions CI is manual to conserve resources. Push focused commits to the default branch, `main`.
