<p align="center">
  <a href="https://phoenixxlabs.com"><img src="docs/images/phoenixxlabs.png" width="76" height="76" alt="PhoenixxLabs"></a>
</p>

<h1 align="center">xmas</h1>

<p align="center">Snow, lights and a Christmas countdown for Claude Code and Codex.</p>

<p align="center">
  <strong><a href="https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-setup.exe">Download xmas Setup for Windows x64</a></strong>
</p>

<p align="center">
  <a href="https://github.com/phoenixxlabs/xmas-cli/releases/latest">Portable ZIP and checksums</a> ·
  <a href="docs/GUIDE.md">User guide</a> ·
  <a href="CHANGELOG.md">What’s new</a>
</p>

<a id="codex"></a>

<p align="center">
  <a href="docs/images/codex.png"><img src="docs/images/codex.png" width="960" alt="Codex running in Windows Terminal with falling snow, a Christmas tree and the countdown"></a>
</p>

Captured in Windows Terminal with Codex. [See the Claude Code sleigh](#sleigh-flyby).

## Install

| Platform | Download |
| --- | --- |
| Windows x64 | [Setup](https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-setup.exe) or [portable ZIP](https://github.com/phoenixxlabs/xmas-cli/releases/latest) |
| macOS | [Apple silicon](https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-macos-arm64.zip) · [Intel](https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-macos-x64.zip) |
| Linux | [x64](https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-linux-x64.zip) · [ARM64](https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-linux-arm64.zip) |

### Install on Windows

Run [**xmas-setup.exe**](https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-setup.exe)
and choose **Yes**. Open a new terminal and run

```powershell
xmas
```

Setup installs for your account and adds `xmas` to your PATH. No administrator rights,
Rust toolchain or Node.js runtime are needed for the wrapper.

### Install on macOS or Linux

Extract the ZIP for your machine, open a terminal in the extracted folder and run
`./xmas`. To use it from any directory, install it for your account.

```sh
mkdir -p "$HOME/.local/bin"
install -m 755 xmas "$HOME/.local/bin/xmas"
export PATH="$HOME/.local/bin:$PATH"
xmas
```

If needed, add that `export` line to `~/.zshrc` or `~/.bashrc` for future shells.
Linux builds target glibc 2.35 or newer. macOS downloads are not Apple-notarized.
See the [user guide](docs/GUIDE.md#installation) for checksums and source builds.

### First launch

On first launch, xmas detects Claude Code and Codex. If both are installed, choose
your default. If only one is installed, xmas selects it automatically. Press Enter
at the YOLO question to keep your agent’s normal controls. Run `xmas --setup`
to change either choice later.

> [!WARNING]
> YOLO skips permission prompts and bypasses the Codex sandbox. The shortcuts
> `-b` and `-y` enable it for one session. Use `--safe` to keep the agent’s own
> controls for one session, even if you saved YOLO as your default.

<a id="terminal-previews"></a>
<a id="claude-code"></a>

## Sleigh flyby

Run `xmas --claude --sleigh` or `xmas --codex --sleigh` to see the flyby.
Press **Ctrl+Alt+R** during a session to call it again.

<p align="center">
  <a href="docs/images/claude.png"><img src="docs/images/claude.png" width="960" alt="Santa and three reindeer crossing a live Claude Code session in Windows Terminal"></a>
</p>

## Make it yours

Your agent keeps its usual sign-in, projects and sessions. Run `claude` or `codex`
directly whenever you want the original display.

| Command | What it does |
| --- | --- |
| `xmas --claude` or `xmas --codex` | Pick an agent for this session |
| `xmas --claude -b` or `xmas --codex -y` | Run either agent in YOLO mode once |
| `xmas --xmas-default` | Show saved choices |
| `xmas --xmas-default codex safe` | Make Codex the default and keep approval prompts |
| `xmas --resume` | Pick a saved session |
| `xmas --calm` | Use lighter snow and fewer animations |
| `xmas --sleigh --santa` | Call the sleigh and Santa |
| `xmas --update` | Check the installed version against the latest stable release |
| `xmas --xmas-update` | Install the latest stable xmas in place from the terminal |
| `xmas --xmas-update-agents` | Check Claude and Codex separately and prompt before installing |
| `xmas --xmas-help` | Show all wrapper options |

Press **Ctrl+Alt+P** to cycle through the three looks. Toggle snow with **Ctrl+Alt+S**
and lights with **Ctrl+Alt+L**. The [user guide](docs/GUIDE.md) covers configuration and shortcuts.

## Licence

**Free for noncommercial use with credit to Phoenixx.** The source is available under
[PolyForm Noncommercial 1.0.0](LICENSE). Anthropic and OpenAI may also use xmas-cli
commercially as a wrapper with credit under the [wrapper exception](COMMERCIAL-LICENSE.md).
No other commercial licence is offered.

[Contributing](CONTRIBUTING.md) · [Architecture](docs/ARCHITECTURE.md) · [Releases](docs/RELEASE.md) · [Security](SECURITY.md)
