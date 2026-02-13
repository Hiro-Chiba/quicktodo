# Contributing

Thanks for considering a contribution to `tui-todo`.

## Prerequisites

- Rust stable toolchain
- Git

## Setup

```bash
git clone https://github.com/Hiro-Chiba/tui-todo.git
cd tui-todo
cargo build
```

## Local Checks (required before PR)

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

## Pull Requests

- Keep changes focused and small.
- Update docs when behavior changes.
- Add or update tests for bug fixes and new behavior.
- Write clear commit messages.

## Release Notes

If a user-visible change is included, update `CHANGELOG.md` (and `CHANGELOG_ja.md` when possible) in the same PR.

