# tui-todo

## Overview

tui-todo is a small Rust terminal task manager with a TUI, CLI, and MCP server. It stores tasks in a dedicated Markdown file.

## Docs

- [Architecture](docs/architecture.md)
- [Quality review](docs/quality-review.md)
- [Minimal scope](MINIMAL_POLICY.md)
- [Release guide](docs/RELEASE_GUIDE.md)

## Rules

Keep the core workflow small and preserve the CLI, MCP tools, and storage format whenever possible. Add dependencies only when the standard library and existing crates are insufficient. Keep English and Japanese user documentation consistent. Run formatting, linting, and tests with both default features and no default features before completing code changes.

Run CI locally before pushing to the default branch. GitHub Actions CI is manual to conserve resources. Make commits that each cover one meaningful change.
