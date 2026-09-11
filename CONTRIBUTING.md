# Contributing

Thanks for considering a contribution to `tui-todo`.

## Prerequisites

- Rust stable toolchain
- Git

## Setup

```bash
git clone https://github.com/Hiro-Chiba/tui-todo.git
cd tui-todo
cargo build --locked
```

## Local Checks (required before PR)

CI runs manually through GitHub Actions. Run the local checks before pushing to the default branch.

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
```

## Pull Requests

- Keep changes focused and small.
- Follow `MINIMAL_POLICY.md` as the default decision rule.
- Update docs when behavior changes.
- Add or update tests for bug fixes and new behavior.
- Write clear commit messages.

## Scope Policy

- New feature proposals are out of scope by default.
- Acceptable scope: bug fixes, safety improvements, docs consistency, dependency maintenance.
- If a change increases user-facing complexity, include a clear justification for why it is necessary.

## Release Notes

If a user-visible change is included, update `CHANGELOG.md` (and `CHANGELOG_ja.md` when possible) in the same PR.
