# Changelog

## 0.3.0

The first native Rust release of xmas for Windows x64. Download the ZIP and matching
SHA-256 checksum below, extract the files and run `xmas.exe --safe`.

**Permission defaults** — Plain `xmas` skips agent permission prompts and bypasses the
Codex sandbox. Run `xmas.exe --xmas-default safe` to keep the agent’s controls by default.

### What changed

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
