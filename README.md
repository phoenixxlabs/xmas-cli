<p align="center">
  <a href="https://phoenixxlabs.com"><img src="docs/images/phoenixxlabs.png" width="76" height="76" alt="PhoenixxLabs"></a>
</p>

<h1 align="center">xmas</h1>

<p align="center">
  Snow, lights and a Santa hat for Claude Code and Codex, written in Rust.
</p>

<p align="center">
  <a href="#get-started">Get started</a> ·
  <a href="docs/GUIDE.md">User guide</a> ·
  <a href="docs/ARCHITECTURE.md">Architecture</a> ·
  <a href="CHANGELOG.md">What’s new</a>
</p>

**xmas** runs [Claude Code](https://claude.com/claude-code) or [Codex](https://github.com/openai/codex)
in a pseudo-terminal and adds a winter scene to the live display. You can still run either agent
directly. Your usual projects, sessions and sign-in stay with the agent.

![Claude Code with snow, lights and a sleigh](docs/images/claude.png)

## Get started

Install the agent you want to use. To build from source on Windows x64, use stable Rust
with the MSVC toolchain, the Windows SDK, Visual Studio C++ Build Tools and CMake.

```powershell
git clone https://github.com/phoenixxlabs/xmas-cli.git
cd xmas-cli
cargo install --path . --locked
xmas --xmas-doctor
```

The executable includes the theme and default settings. Native agent installations need no Node.js
runtime. If you previously linked the npm wrapper, check which command PowerShell finds with
`Get-Command xmas -All`. The Cargo installation normally lives in `$HOME\.cargo\bin\xmas.exe`.

> **Permission prompts**
>
> Plain `xmas` skips agent permission prompts by default. With Codex this also bypasses the sandbox.
> Use `xmas --safe` for one run or `xmas --xmas-default safe` to keep the agent’s prompts by default.

```powershell
xmas --safe                   # Claude Code
xmas --safe --codex           # Codex
xmas --safe --resume          # Open the session picker
xmas sessions                 # List sessions in this folder
xmas --safe --santa --sleigh  # Call both visitors
```

Switch between `--calm`, `--festive` and `--max` with **Ctrl+Alt+P**.
The [user guide](docs/GUIDE.md) covers hotkeys, configuration, updates and session management.

![Codex with the greeting and snow](docs/images/codex.png)

## Development

```powershell
cargo build --release --locked
cargo test --locked
```

See [Contributing](CONTRIBUTING.md) for the terminal tests and screenshot tools.
Report sensitive issues using the [security policy](SECURITY.md).

## Licence

[MIT](LICENSE) · Phoenixx Labs
