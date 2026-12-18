# Changelog

## Unreleased

- Scroll through up to 2,000 lines of terminal history with the mouse wheel. Typing returns to live output.
- Stop the wheel from going through Claude's earlier prompts when there is no history yet, or when Windows drops
  Claude's request for the mouse. The arrow keys still do that.
- Hide the live cursor while reading history and leave mouse handling to applications that request it.
- Keep the greeting visible on narrow terminals by dropping the countdown when it no longer fits.

## 0.4.3

- Keep table dividers and inline rules free of lights and snowdrifts while retaining
  animated lights and settling snow on prompt borders.

## 0.4.2

- Keep the Santa hat and coloured Codex wreath visible behind terminal output.
  Text keeps its foreground and formatting. Clearing it reveals the full artwork again.

## 0.4.1

- Install the latest stable xmas in place with `xmas --xmas-update` on Windows, Linux and macOS.
- Keep `xmas --update` as a text-only check. Check agents separately with `xmas --xmas-update-agents`.
- Verify archive size, SHA-256 and the staged executable version before replacing xmas.

## 0.4.0

Native builds for Linux x64, Linux ARM64, Apple silicon and Intel Macs join Windows x64.
Each ZIP includes the executable, documentation, licences and third-party notices.
Use `xmas --update` to check for releases and `xmas --xmas-update` to get the download
for your system. The macOS builds are not notarized.

[Installation and downloads](https://github.com/phoenixxlabs/xmas-cli#install)

## 0.3.4

Run `xmas --update` for a fresh version check without installing anything.
The CLI checks the PhoenixxLabs CDN first and falls back to GitHub Releases.
The Windows build now uses windows-sys 0.101.0 and walkdir 3.1.0.

[Download xmas Setup for Windows x64](https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-setup.exe)

## 0.3.3

Run `xmas` to detect Claude Code and Codex and save your preferred agent.
Press Enter to keep the agent’s normal controls. Run `xmas --setup` to choose again.
Existing saved settings are preserved. For one session, `-b` and `-y` both enable
YOLO, skipping permission prompts and bypassing the Codex sandbox. Use `--safe`
to keep the agent’s controls for one session.

Call the new sleigh with `--sleigh` or **Ctrl+Alt+R**. Santa carries wrapped
presents on gold runners, pulled by up to three reindeer.

The Codex background logo now looks like an evergreen wreath with frosted edges,
twinkling lights and a Santa hat. The hat stays out of the way of chat text.
Use `--no-lights` for a still wreath or set `"codex": { "logo": false }` to hide it.

[Download xmas Setup for Windows x64](https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-setup.exe)

## 0.3.1

**[Download xmas Setup for Windows x64](https://github.com/phoenixxlabs/xmas-cli/releases/latest/download/xmas-setup.exe)**

Run Setup, open a new terminal and type `xmas --safe` or `xmas --codex --safe`.
The installer adds xmas to your user PATH. A portable ZIP and SHA-256 checksums are also available.

Plain `xmas` skips agent permission prompts and bypasses the Codex sandbox.
Use `xmas --xmas-default safe` to keep the agent’s own controls.

### What changed

- Added per-user Windows Setup, removal through Windows Settings and stable GitHub release checks.
- Adopted PolyForm Noncommercial 1.0.0 with attribution to Phoenixx and a credited wrapper exception for Anthropic and OpenAI.

- Replaced the Node.js wrapper with a single executable that embeds the theme and winter settings.
- Reused terminal buffers and bounded the queue between the child process and renderer.
- Added sleigh flights, Santa’s visits, lights on table borders and a resizable Codex backdrop.
- Added clickable URLs and file paths, persistent agent defaults and optional update checks.
- Preserved existing configuration files, session discovery and resume commands.

The archive includes the user guide, licence and dependency notices. Existing users can run
`Get-Command xmas -All` to check which installation PowerShell launches.

## 0.2.0

- Codex support: `xmas --codex`, with `--claude` to switch back and an `agent` config key for the default.
- The default look is now `--max`.
- Permission prompts are skipped by default (`--safe` or `"yolo": false` turns it off).
- `--resume [id]`, `--continue` and `--last` work for both agents.
- `xmas sessions [--all] [-n N]` lists saved sessions with their ids.
- On exit, xmas prints the session id and the commands to resume it.
- A shorter, coloured `--help`.
- Animation keeps running while the window is unfocused.

## 0.1.0

- First version: Claude Code inside a pseudo-terminal with snow, lights, a Santa-hat mascot, winter
  words and an optional top band.
