# Contributing to xmas

Use the current stable Rust toolchain. On Windows, install the MSVC C++ Build Tools,
Windows SDK and CMake. Linux and macOS builds need CMake and a native C compiler.

## Before opening a pull request

```powershell
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --release --locked
```

The suite includes a nested PTY test. The ignored `fixture` entry is the child process
launched by that test. It needs neither an account nor a locally installed agent.

For rendering changes, check the greeting, input area, animated sprites, Unicode and
resizing. For launch changes, check direct execution, forwarded arguments and exit codes.
Keep changes and commits focused. Start each commit subject with a verb and describe the
observable change.

## Optional checks with installed agents

Build the debug executable before running the development tools. Run the live smoke test
from a project you already trust. It opens Claude’s slash menu and exits without sending a prompt.

```powershell
cargo build --locked
cargo run --locked --example real-smoke
cargo run --locked --example shot -- --out shots/idle.png --args "--max --sleigh" --wait 6500
cargo run --locked --example shot -- --args "--codex" --cols 130 --rows 38 --out shots/codex.png
```

The screenshot tool uses an isolated xmas and Claude home unless you pass `--theme-home`.
Use `--font` for a custom TrueType font, `--bin` for a Claude fixture, `--cwd` for the working
directory and `--dump` for text output. To capture a second frame, use `--type`, `--then`
and `--out2`. A third frame uses `--then2` and `--out3`. Delays are in milliseconds.

Keep account details, real prompts and session IDs out of public examples.
Contributions must be yours to license under [the project terms](LICENSE), including
the [credited wrapper exception](COMMERCIAL-LICENSE.md).

See the [architecture notes](docs/ARCHITECTURE.md) and [security policy](SECURITY.md).
