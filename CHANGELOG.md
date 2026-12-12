# Changelog

## Unreleased

- Rewrote xmas and its terminal tools in Rust. Install this checkout with `cargo install --locked --path .`.
- Embedded the winter settings and theme in the executable. The wrapper uses the existing configuration file and session directories.
- Bounded the PTY queue, reused frame buffers and limited link scanning to two rows of scratch space.
- Replaced the Node development tools with Cargo tests, a live Claude smoke test and a PNG screenshot example.

- Codex no longer starts with a `-c` override (it made Codex run without its shared background server); the alt-screen override is only added under zellij.
- The Codex logo backdrop follows the window when it is resized (re-centred if it started centred, hidden if it no longer fits) and ignores the reflowed copy Codex draws at the new size.
- Table borders (`┌─┬─┐`, `├─┼─┤`, `└─┴─┘`) get lights like any other rule; the joints used to split them into runs too short to count.
- `xmas --xmas-default [claude|codex] [safe|yolo]` sets which agent plain `xmas` runs and whether permission prompts are skipped, and shows the current choice when given nothing.
- xmas checks once a day for a newer xmas, Claude Code or Codex. It shows a note, `xmas --xmas-update` updates xmas, and Claude and Codex are only updated after you say yes (`updateCheck` in the config, `XMAS_NO_UPDATE_CHECK`).
- URLs and file paths in the agent's output are links; Ctrl+click opens them, and links the agent sets itself survive the redraw.
- The sleigh only drops presents. A small Santa now visits along the bottom now and then for one treat at a time (cookies, milk, cocoa or a carrot) (`visit` in the config, `--santa`, `Ctrl+Alt+V`).
- Codex keeps its startup logo as a dim backdrop (`codex.logo` in the config).
- `--sleigh` sends the sleigh across right away; it flies at the highest empty rows and dodges text that arrives.
- A sleigh and reindeer fly across the screen now and then (`flyby` in the config, `Ctrl+Alt+R` to call them).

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
