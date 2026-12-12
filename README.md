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

## Install on Windows

Run [**xmas-setup.exe**](https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-setup.exe)
and choose **Yes**. Open a new terminal and start your installed agent.

```powershell
xmas --safe           # Claude Code
xmas --codex --safe   # Codex
```

Setup installs for your account and adds `xmas` to your PATH. No administrator rights,
Rust toolchain or Node.js runtime are needed for the wrapper.

> [!IMPORTANT]
> Plain `xmas` skips permission prompts and bypasses the Codex sandbox.
> Run `xmas --xmas-default safe` once to keep the agent’s own controls by default.

![Claude Code with snow, lights and the sleigh](docs/images/claude.png)

## Make it yours

Your agent keeps its usual sign-in, projects and sessions. Run `claude` or `codex`
directly whenever you want the original display.

| Command | What it does |
| --- | --- |
| `xmas --xmas-default codex safe` | Make Codex the default and keep approval prompts |
| `xmas --resume` | Pick a saved session |
| `xmas --calm` | Use lighter snow and fewer animations |
| `xmas --sleigh --santa` | Call the sleigh and Santa |
| `xmas --xmas-update` | Open the latest installer |
| `xmas --xmas-help` | Show all wrapper options |

Press **Ctrl+Alt+P** to cycle through the three looks. Toggle snow with **Ctrl+Alt+S**
and lights with **Ctrl+Alt+L**. The [user guide](docs/GUIDE.md) covers configuration and shortcuts.

![Codex with falling snow and a Christmas countdown](docs/images/codex.png)

## Licence

**Free for noncommercial use with credit to Phoenixx.** The source is available under
[PolyForm Noncommercial 1.0.0](LICENSE). Anthropic and OpenAI may also use xmas-cli
commercially as a wrapper with credit under the [wrapper exception](COMMERCIAL-LICENSE.md).
No other commercial licence is offered.

[Contributing](CONTRIBUTING.md) · [Architecture](docs/ARCHITECTURE.md) · [Releases](docs/RELEASE.md) · [Security](SECURITY.md)
