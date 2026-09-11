# Releasing

A version tag creates a GitHub Release with binaries and checksums. Publishing to crates.io is a separate manual action.

## Prepare

Update the version in Cargo.toml and refresh Cargo.lock with `cargo check`. Move the relevant CHANGELOG.md entries from Unreleased into the new version section. The tag must match the package version, including any prerelease suffix.

Run the local checks in [README.md](../README.md#development), then verify the package.

```bash
cargo package --locked
cargo publish --locked --dry-run
```

Before a release, run the manual CI workflow with `compatibility` enabled to check Linux, macOS, Windows, and the minimum Rust version. Ordinary pushes do not run CI.

## Release binaries

Commit the version and changelog, push to master, and create an annotated tag.

```bash
git tag -a vX.Y.Z -m "Release vX.Y.Z"
git push origin vX.Y.Z
```

Check that the Release workflow succeeds and the release notes match the changelog. Verify the Linux x86_64, macOS x86_64 and arm64, and Windows x86_64 archives and checksums-sha256.txt. Each archive includes the executable, license, and both READMEs. Use a matching prerelease version and tag to rehearse this process.

## Publish to crates.io

When ready to publish the crate, run the following command.

```bash
cargo publish --locked
```

Check installation with `cargo install --locked quicktodo` in a clean environment and verify `quicktodo --help` and the README examples.
