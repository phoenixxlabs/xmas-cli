# Releasing xmas

A push to `main` runs Windows x64, Linux x64 and ARM64, and macOS Intel and Apple silicon builds.
Each native job tests a real pseudo-terminal, packages an executable and verifies the extracted file.
Publishing depends on all five jobs. The `check` job verifies the version,
hashes the ZIP and runs the extracted executable. It uploads that exact package for the
release job. Pull requests and manual CI runs can build packages but cannot publish them.

## Distribution

The PhoenixxLabs CDN polls public stable releases every minute. It verifies
GitHub asset digests, each checksum file and the copy of the ZIP embedded in Setup
before publishing [latest.json](https://cdn.phoenixxlabs.com/xmas-cli/latest.json).
Versioned files are immutable. Run `xmas --update` to check the published version.
The server needs no GitHub account or upload token.

## Prepare a version

1. Change the package version in `Cargo.toml` and run `cargo check` to update `Cargo.lock`.
2. Move the relevant changelog entries under a heading such as `## 0.3.1`. The release job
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
cargo test --locked --all-targets
cargo build --release --locked
cargo run --locked --example package-release
cargo rustc --release --locked --example setup -- --cfg xmas_bundle
Copy-Item target/release/examples/setup.exe target/packages/xmas-setup.exe
```

The installer, ZIP and ZIP checksum are in `target/packages/`. The packaging tool checks the
binary version and bundles the executable, guides, licence, changelog and licence files for
the target’s Cargo dependency graph. Setup embeds this ZIP. CI verifies installation,
upgrade, PATH restoration and removal using a temporary registry subkey and directory.
It also produces a SHA-256 file for Setup. Keep the asset name `xmas-setup.exe` stable
so the download link continues to work across releases.
