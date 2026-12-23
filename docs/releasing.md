# Releasing

A version tag creates a GitHub Release with binaries and checksums. The crate is installed from the repository, and `publish = false` in Cargo.toml keeps it off crates.io.

## Prepare

Update the version in Cargo.toml and refresh Cargo.lock with `cargo check`. Move the relevant CHANGELOG.md entries from Unreleased into the new version section. The tag must match the package version, including any prerelease suffix.

Run the local checks in [README.md](../README.md#contributing). Check that CI passes on `main`, including macOS and Windows.

## Release binaries

Merge the version and changelog through a pull request. Then create an annotated tag on the updated `main`.

```bash
git tag -a vX.Y.Z -m "Release vX.Y.Z"
git push origin vX.Y.Z
```

Check that the Release workflow succeeds and the release notes match the changelog. Verify the Linux x86_64, macOS x86_64 and arm64, and Windows x86_64 archives and checksums-sha256.txt. Each archive includes the executable, license, and both READMEs. Use a matching prerelease version and tag to rehearse this process.
