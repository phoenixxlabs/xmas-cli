# Using xmas

## Installation

Run [xmas Setup for Windows](https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-setup.exe)
and open a new terminal. Setup installs in `%LOCALAPPDATA%\Programs\PhoenixxLabs\xmas`
and registers an entry under **Settings → Apps → Installed apps**. Uninstalling keeps your
configuration and agent sessions. If an older installation takes precedence, check
`Get-Command xmas -All` in PowerShell.

For a portable copy, extract the ZIP on the [Releases page](https://github.com/phoenixxlabs/xmas-cli/releases/latest)
and run `.\xmas.exe --safe` in that folder. To verify Setup manually, compare
`Get-FileHash .\xmas-setup.exe -Algorithm SHA256` with the first field of `xmas-setup.exe.sha256`.

On Linux or macOS, run `uname -m`. Choose x64 for `x86_64` and ARM64 for
`arm64` or `aarch64`. Download the ZIP and its matching `.sha256` file from
[Releases](https://github.com/phoenixxlabs/xmas-cli/releases/latest). For example,
on Apple silicon, run `shasum -a 256 -c xmas-macos-arm64.zip.sha256` before
extracting. On Linux, use `sha256sum -c` with the corresponding checksum file.
Run the included `./xmas` or follow the [per-user instructions](../README.md#install-on-macos-or-linux).
To remove that installation, delete only `~/.local/bin/xmas`. Configuration remains
in `~/.xmas`. macOS downloads are not notarized. To build from a source checkout
with stable Rust, a C toolchain and CMake, run `cargo install --locked --path .`.

## Commands

| Command                 | What it does                                           |
| ----------------------- | ------------------------------------------------------ |
| `xmas`                  | Detect installed agents on first use, then use saved choices |
| `xmas --setup`          | Choose the default agent and permission mode again |
| `xmas -b` or `xmas -y` | Enable YOLO for one interactive session |
| `xmas --codex`          | Codex instead (`--claude` switches back)               |
| `xmas --resume [id]`    | Resume a session, with a picker when no id is given    |
| `xmas --continue`       | Continue the most recent session (`--last` also works) |
| `xmas sessions [--all]` | List sessions in this folder or use `--all` for every folder       |
| `xmas --safe`           | Keep the agent's own permission prompts                |
| `xmas --xmas-default`   | Show or set what plain `xmas` does (see below)         |
| `xmas --sleigh`         | Send the sleigh across right away                      |
| `xmas --santa`          | Have the little Santa visit right away                 |
| `xmas --calm`           | A quieter look (`--festive` sits in between)           |

"Skipping permission prompts" means `claude --dangerously-skip-permissions` and
`codex --dangerously-bypass-approvals-and-sandbox`. Use `--safe`, or set
`"yolo": false` in the config, if you want the prompts back.

On the first interactive `xmas` launch, choose **1** for Claude Code or **2** for
Codex. With only one installed, that choice is automatic. Press Enter to keep
the agent’s normal controls or answer **y** to enable YOLO by default.
An explicit agent skips setup. For example, `xmas --claude -b` and `xmas --claude -y`
are equivalent, as are `xmas --codex -b` and `xmas --codex -y`. None of these
commands changes your saved preferences. Pipes and utility commands never ask questions.

Use these commands to change the defaults.

```
xmas --xmas-default codex      # run Codex by default
xmas --xmas-default claude     # run Claude Code by default
xmas --xmas-default safe       # keep permission prompts
xmas --xmas-default yolo       # skip them
xmas --xmas-default codex safe # several at once
xmas --xmas-default            # show the current defaults
```

This writes `agent` and `yolo` in the config file. The flags above (`--claude`, `--codex`, `--safe`,
`--yolo`) still override it for a single run.

Anything xmas doesn't recognise is passed to the agent, so `xmas --model opus "fix the tests"` works.
Claude print mode (`-p`), pipes and the agent's own subcommands (`mcp`, `exec`, `update`, ...) run the agent
directly with no wrapper. When a session ends, xmas prints its id and the commands to resume it.

## What you get

Snow falls in empty space only, never over text and never in the prompt box. Flakes that reach one of
Claude's rules settle into small drifts and melt. Lights run along the same rules and chase while a
turn is running. The mascot gets a red coat and a Santa hat, and the spinner verbs, tips and the
finished-turn line are swapped for winter ones. The `--max` look adds a greeting and countdown across
the top row.

### Animated visitors

- A sleigh and reindeer fly through the highest empty rows, dropping presents. This happens every few
  minutes and sometimes when a turn finishes. It's off in the `--calm` look.
- A small Santa walks along the bottom to one treat left out for him (cookies, milk, cocoa or the
  reindeer's carrot), finishes it, says thanks and leaves a present. It's a different treat each time.
  `xmas --santa` calls him straight away.
- When Codex clears its startup logo, xmas keeps it as an evergreen wreath behind the snow
  and sleigh. A Santa hat appears when there’s room. Use `--no-lights` to switch off the
  twinkling bulbs or set `"codex": { "logo": false }` to hide the entire background logo.

The sleigh, visitor and snow use blank cells. Lights and drifts follow continuous horizontal
rules spanning at least 90% of the terminal and 20 columns. Table joints, column gaps
and inline text keep their original formatting.

### Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+Alt+S` | Toggle snow |
| `Ctrl+Alt+L` | Toggle lights |
| `Ctrl+Alt+P` | Cycle through calm, festive and max |
| `Ctrl+Alt+R` | Call the sleigh |
| `Ctrl+Alt+V` | Call Santa |

## Config

Edit `~/.xmas/config.json` to change the display while xmas is running. Unknown keys are ignored and recorded when logging is enabled.

```json
{
  "preset": "max",
  "agent": "claude",
  "yolo": false,
  "snow": { "enabled": true, "density": 0.011, "wind": 1 },
  "lights": { "enabled": true, "spacing": 7 },
  "claude": { "bin": null, "settings": {} },
  "codex": { "bin": null, "logo": true }
}
```

`claude.settings` is merged over the winter settings xmas hands to Claude, for example
`{ "editorMode": "vim" }`. `XMAS_CLAUDE_BIN` and `XMAS_CODEX_BIN` override which binary is run.
`xmas --xmas-config` prints the file path.

## Diagnostics

- `xmas --xmas-help` prints wrapper options. `xmas --claude --help` prints the agent’s help.
- `xmas --xmas-doctor` checks the PTY, both executables, configuration and winter settings. It reports a missing agent even if you only use the other one.
- `--xmas-log` writes diagnostics to the xmas home directory. Use `--xmas-log=path` or `XMAS_LOG` to choose another file.
- `--xmas-plain` mirrors the child without the winter layer. `--xmas-no-settings` skips Claude settings injection.
- `XMAS_HOME`, `CLAUDE_CONFIG_DIR` and `CODEX_HOME` select the respective configuration directories.

## Updates

Run `xmas --update` to compare installed and latest versions immediately. This command
does not launch an agent or install anything. The [PhoenixxLabs feed](https://cdn.phoenixxlabs.com/xmas-cli/latest.json)
mirrors stable GitHub releases every minute. If the feed is unavailable, xmas
checks GitHub directly. Interactive sessions check for xmas and agent updates once a day.
Set `"updateCheck": false` or `XMAS_NO_UPDATE_CHECK=1` to disable background checks.

Run `xmas --xmas-update` to install the latest stable version directly in your terminal.
xmas verifies the archive size, SHA-256 digest and executable version, then replaces
the copy you launched. Its directory must be writable. Existing sessions keep running.
Your settings stay in place. Releases before 0.4.1 need a one-time upgrade via
[Releases](https://github.com/phoenixxlabs/xmas-cli/releases/latest) or Cargo.

Use `xmas --xmas-update-agents` to check Claude and Codex separately. Agent updates
require confirmation. A decline lasts until the next version. Automatic Codex installation is only available for recognised npm installations.

## Scrollback

Use the mouse wheel to move three lines at a time through up to 2,000 lines of
normal terminal output. Type to return to the live prompt. The greeting stays
in place while you scroll. On narrow screens the countdown disappears first.

Applications that request mouse input or use the alternate screen handle their
own scrolling. In terminals with mouse reporting, hold Shift while dragging
to select text if your terminal supports that shortcut.

## Terminal support

Use a UTF-8 terminal with true colour and a monospace font that covers block, braille and
box-drawing characters. Windows uses ConPTY. Linux and macOS use native pseudo-terminals. Kitty graphics and
keyboard extensions are outside the wrapper’s terminal protocol. Ctrl+click opens web links
and existing paths. If the terminal reserves a hotkey, change its binding in `hotkeys`.
