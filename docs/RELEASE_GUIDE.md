# Release Guide

This project uses a semi-automated release flow:

- Tag push creates GitHub Release and binary artifacts.
- `crates.io` publish is **manual**.
- CI does **not** publish to `crates.io`.

## 1. Prepare release commit

1. Update version in `Cargo.toml`.
2. Update `CHANGELOG.md` (and `CHANGELOG_ja.md` if possible).
3. Run local checks:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

## 2. Push version and tag

```bash
git add .
git commit -m "release: vX.Y.Z"
git push origin master
git tag vX.Y.Z
git push origin vX.Y.Z
```

## 3. Verify GitHub Release workflow

1. Open Actions and confirm `Release` workflow succeeds.
2. Confirm artifacts and `checksums-sha256.txt` are attached to the release.
3. Confirm release notes contain the `CHANGELOG` section for that version.

## 4. Manual crates.io publish (later timing)

Run this only when you intentionally want to publish:

```bash
cargo publish
```

Recommended preflight:

```bash
cargo package
```

## 5. Post-release checks

- `cargo install tui-todo` works on a clean environment.
- `tui-todo --help` works.
- README examples still match actual command behavior.

