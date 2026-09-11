# Public readiness review

Reviewed on 2026-09-12 JST against the minimal policy, with fileview and tomatui as reference projects. Changes are grouped into focused commits for the default branch, `master`. Publishing and repository visibility changes are separate release actions.

## Changes

Preserved the existing commands and core workflow. Used standard-library file locks and unique temporary files for concurrent writers. Added conditional saves for TUI conflicts and CLI deletion confirmation. Fixed repeated `done`, same-process MCP initialization, Markdown escaping, and important-task output.

Bounded MCP input during reading, validated JSON-RPC envelopes, and added ping handling. Deferred external reloads while editing, filtered watcher events, restored terminal state on startup errors, and fixed long Unicode input and detail rendering. Builds without the watcher now block while idle instead of polling.

Kept direct dependencies unchanged. Updated anyhow and Ratatui patch releases and their transitive dependencies to clear the advisories reported by cargo-audit. Updated bilingual usage instructions, CI coverage, and release archives, including macOS arm64.

## Verification

On macOS arm64, both Rust 1.98 and the declared minimum Rust 1.90 passed 147 tests with default features and 144 with no default features. Coverage includes concurrent subprocess additions, changes during clear confirmation, MCP storage switching, oversized requests, and TUI state conflicts.

Formatting, Clippy for both feature sets, documentation compilation, cargo-audit, and workflow validation with actionlint and shellcheck passed. `cargo package --locked --allow-dirty` and `cargo publish --locked --allow-dirty --dry-run` passed without publishing.

A pseudo-terminal smoke test verified Japanese bracketed paste and persistence, external reload, small-terminal detail display, clean exit, and restoration of terminal attributes. An idle observation produced no terminal output.

## Measurements

Measured release builds with Rust 1.98 on the same macOS arm64 machine. CLI timings are medians of 100 subprocess runs with stdout discarded. They include process startup and are observations, not portable performance guarantees.

| Measurement | Before | After |
| --- | --- | --- |
| Default binary size | 1,164,176 bytes | 1,164,400 bytes |
| Empty `list` | 2.816 ms | 2.738 ms |
| `list` with 10,000 tasks | 7.544 ms | 7.577 ms |
| Peak RSS for that list, one run | 7,241,728 bytes | 7,258,112 bytes |

The minimal binary is 1,058,896 bytes. Default size and measured speed are effectively unchanged while correctness improves. No runtime framework or new direct dependency was needed.

## Remaining release checks

GitHub Actions CI runs only when manually requested, following the repository owner’s preference to conserve resources. Linux and Windows CI jobs and the actual GitHub release workflow still need to run remotely. The Unix archive layout was checked locally. Repository visibility remains private and no release was published.

File locks coordinate tui-todo processes. Unrelated editors can ignore advisory locks, and external edits that preserve the modification time cannot be detected by the timestamp-based conflict check. Keep this dedicated Markdown file separate from general notes, since saving rewrites recognized tasks and does not preserve unrelated prose.
