# Release Guide

This project uses a semi-automated release flow:

- Tag push creates GitHub Release and binary artifacts.
- `crates.io` publish is **manual**.
- CI does **not** publish to `crates.io`.

## 1. Prepare release commit

1. Update version in `Cargo.toml` and refresh `Cargo.lock` with `cargo check`. The tag must match the package version.
2. Update `CHANGELOG.md` (and `CHANGELOG_ja.md` if possible).
3. Run local checks:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
```

## 2. Push version and tag

```bash
git add Cargo.toml Cargo.lock CHANGELOG.md CHANGELOG_ja.md
git commit -m "release: vX.Y.Z"
git push origin master
git tag vX.Y.Z
git push origin vX.Y.Z
```

## 3. Verify GitHub Release workflow

1. Open Actions and confirm `Release` workflow succeeds.
2. Confirm Linux x86_64, macOS x86_64 and arm64, and Windows x86_64 archives and `checksums-sha256.txt` are attached to the release. Archives include the binary, license, and both README files.
3. Confirm release notes contain the `CHANGELOG` section for that version.

## 4. Manual crates.io publish (later timing)

Run this only when you intentionally want to publish:

```bash
cargo publish --locked
```

Recommended preflight:

```bash
cargo package --locked
```

## 5. Post-release checks

- `cargo install --locked tui-todo` works on a clean environment.
- `tui-todo --help` works.
- README examples still match actual command behavior.

