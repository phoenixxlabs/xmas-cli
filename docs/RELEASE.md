# Releasing xmas

A push to `main` runs the Windows build and tests. The `check` job verifies the version,
hashes the ZIP and runs the extracted executable. It uploads that exact package for the
release job. Pull requests and manual CI runs can build packages but cannot publish them.

## Prepare a version

1. Change the package version in `Cargo.toml` and run `cargo check` to update `Cargo.lock`.
2. Move the relevant changelog entries under a heading such as `## 0.3.0`. The release job
   reads that section from the packaged changelog.
3. Submit the changes together. Require the `check` status on protected branches. The
   release job only runs after the changes reach `main`.
4. After CI completes, check the [Releases page](https://github.com/phoenixxlabs/xmas-cli/releases).
   Versions with a suffix such as `-beta.1` produce prereleases.

The publisher reads the current `main` commit and existing tags before publishing. A newer
commit or an existing version tag causes a skip. A release uses the tested commit SHA and
never commits to the branch. If publishing failed before creating the tag, rerun the failed
job on the original push. Investigate any existing draft or tag before retrying.
For a corrected published build, increment the version.

## Build a local package

Run these commands from the project root on Windows x64 with the default Cargo target directory.

```powershell
cargo test --locked
cargo build --release --locked
cargo run --locked --example package-release
```

The ZIP and its SHA-256 file are in `target/packages/`. The packaging tool checks the
binary version and bundles the executable, guides, licence, changelog and licence files for
the target’s Cargo dependency graph. Its ZIP and hashing dependencies are development-only.
