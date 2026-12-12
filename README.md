<p align="center">
  <a href="https://phoenixxlabs.com"><img src="docs/images/phoenixxlabs.png" width="76" height="76" alt="PhoenixxLabs"></a>
</p>

<h1 align="center">xmas</h1>

<p align="center">
  A winter terminal for Claude Code and Codex, written in Rust.
</p>

<p align="center">
  <a href="https://github.com/phoenixxlabs/xmas-cli/releases/latest">Download for Windows x64</a> ·
  <a href="#install-on-windows">Install</a> ·
  <a href="docs/GUIDE.md">User guide</a> ·
  <a href="CHANGELOG.md">What’s new</a>
</p>

**xmas** adds falling snow, lights and a Christmas countdown to
[Claude Code](https://claude.com/claude-code) and [Codex](https://github.com/openai/codex).
It runs your installed agent in a pseudo-terminal and draws the scene around the live output.
Your sign-in, projects and saved sessions stay with the agent. Run `claude` or `codex`
directly whenever you want the original interface.

![Claude Code with snow, lights, Santa and a sleigh](docs/images/claude.png)

> [!IMPORTANT]
> **Plain `xmas` skips agent permission prompts by default.** For Codex, this also bypasses
> the sandbox. Use `--safe` to keep the agent’s own controls. The installation steps below
> show how to save that choice for future sessions.

## Install on Windows

You need Windows x64, a terminal with true colour and at least one installed agent.
The ZIP includes the winter theme and settings. The wrapper runs without a Rust or Node.js installation.

1. Download the Windows x64 ZIP and its matching `.sha256` file from
   [the latest release](https://github.com/phoenixxlabs/xmas-cli/releases/latest).
   Sign in to GitHub with repository access if prompted.
2. Open PowerShell in the download folder. Verify the checksum and extract the archive.
3. Run the command for the agent you use.

```powershell
$zip = Get-ChildItem xmas-cli-v*-windows-x64.zip | Sort-Object LastWriteTime -Descending | Select-Object -First 1
$expected = (Get-Content "$($zip.FullName).sha256" -Raw).Split(' ')[0]
if ((Get-FileHash $zip.FullName -Algorithm SHA256).Hash -ne $expected) { throw 'Checksum mismatch' }
Expand-Archive -LiteralPath $zip.FullName -DestinationPath "$HOME\Tools\xmas" -Force
Set-Location "$HOME\Tools\xmas"

.\xmas.exe --xmas-default safe
.\xmas.exe --claude
# Or run .\xmas.exe --codex
```

Add `$HOME\Tools\xmas` to your user `Path` to run `xmas` from any project.
If you previously used the npm wrapper, run `Get-Command xmas -All` and check that
`xmas.exe` appears first. You can keep your existing `~/.xmas/config.json`.

## Everyday commands

| Command | What it does |
| --- | --- |
| `xmas --xmas-default codex safe` | Make Codex the default and keep its approval prompts |
| `xmas --claude --safe` | Open Claude Code for this session |
| `xmas --resume` | Open the selected agent’s session picker |
| `xmas --continue` | Continue the most recent session |
| `xmas sessions --all` | List saved sessions across folders |
| `xmas --calm` | Reduce snowfall and turn off scheduled visitors |
| `xmas --max --sleigh --santa` | Show the countdown and call both visitors |
| `xmas --xmas-config` | Print the configuration path |
| `xmas --xmas-doctor` | Check both agents, terminal support and winter settings |

Unrecognised flags go to the agent. Use `--` to pass an option that xmas would otherwise
consume. Print mode, pipes and utility commands run directly, so scripts receive the agent’s output.

## The winter scene

Snow settles along Claude’s horizontal rules, and the lights chase while a turn is running.
The sleigh crosses the highest open rows. Santa visits for a treat and leaves a present.
Codex keeps a dim copy of its startup logo behind the session.

![Codex with a winter greeting and falling snow](docs/images/codex.png)

| Shortcut | Action |
| --- | --- |
| **Ctrl+Alt+S** | Toggle snow |
| **Ctrl+Alt+L** | Toggle lights |
| **Ctrl+Alt+P** | Cycle through calm, festive and max |
| **Ctrl+Alt+R** | Call the sleigh |
| **Ctrl+Alt+V** | Invite Santa |

Edit `~/.xmas/config.json` while xmas is running to adjust the display. See the
[user guide](docs/GUIDE.md) for hotkeys, agent paths, configuration examples and updates.

## Build from source

Use stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools, the Windows SDK and CMake.

```powershell
git clone https://github.com/phoenixxlabs/xmas-cli.git
cd xmas-cli
cargo test --locked
cargo install --locked --path .
xmas --xmas-version
```

## Releases and development

Each new version reaching `main` produces a [GitHub release](https://github.com/phoenixxlabs/xmas-cli/releases)
after Windows CI verifies the packaged executable. Download the latest ZIP to update a portable
installation. For a Cargo installation, `xmas --xmas-update` builds from GitHub and requires
Git access to the repository.

- [Architecture](docs/ARCHITECTURE.md) covers the PTY, renderer and animation loop.
- [Contributing](CONTRIBUTING.md) explains how to run the tests and capture screenshots.
- [Release process](docs/RELEASE.md) describes versioning, packaging and publication.
- [Security policy](SECURITY.md) covers trust, permissions and private reports.

## Licence

[MIT](LICENSE) · Phoenixx Labs
