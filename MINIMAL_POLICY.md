# Minimal Policy

`tui-todo` is intentionally minimal and is treated as feature-complete for its core purpose.

## Core Purpose

- Simple terminal todo management for individual use
- Fast startup and low cognitive load
- Predictable file-based storage

## What We Accept

- Bug fixes
- Data-safety improvements (save/load/conflict handling)
- Documentation consistency updates
- Dependency maintenance for compatibility/security

## What We Avoid by Default

- New major commands and subcommands
- UI complexity for non-essential workflows
- Optional layers that increase configuration burden

If a proposal adds user-facing complexity, it should be rejected unless it clearly prevents data loss or fixes a serious usability failure.

