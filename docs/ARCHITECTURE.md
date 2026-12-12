# Architecture

## Launch

`src/main.rs` handles local commands before starting a child. `src/cli.rs` resolves the agent
from the environment, configuration or installed binaries. Pipes, print mode and agent utility
commands inherit the original streams. Interactive launches use a pseudo-terminal through
`portable-pty`. On Windows the backend is ConPTY.

The JSON in `assets/` is compiled into the executable. Configuration merges the preset, file
and command-line overrides in that order. The host checks for file changes every 200 ms.
Invalid edits leave the running configuration intact. Defaults are written through a temporary
file in the destination directory.

## Terminal loop

`src/host.rs` owns the PTY, terminal emulator, renderer and effect state. Two reader threads
feed a bounded queue of eight messages, each at most 16 KiB. A single loop applies input and
output in arrival order. The console guard restores the terminal on return or unwinding.

- `input.rs` handles split escape sequences, focus, mouse reports, hotkeys and bracketed paste.
  The band occupies one terminal row, so the host adjusts child dimensions and mouse coordinates together.
- `alacritty_terminal` parses child output, including synchronised updates. The host sends
  device and colour replies to the child and forwards title, notification and clipboard sequences.
- `screen.rs` snapshots the visible cells into reusable rows. The renderer swaps its previous
  and current buffers, compares styles and characters, and emits changed runs. A resize invalidates
  the previous frame. The terminal retains at most 200 lines of normal-screen history.
- `links.rs` maps UTF-8 byte offsets to terminal columns. It handles a wrapped URL with one
  extra row of scratch space. Explicit OSC 8 links take precedence.

## Animation

Screen changes trigger a fresh landmark scan. Between updates the compositor reuses the base
screen and advances effects on a monotonic clock. Claude’s rules and Codex’s prompt define the
lower boundary. The greeting is disabled in windows smaller than 30 columns or eight rows.

`effects.rs` handles the greeting, mascot, completed turns, lights and Codex backdrop.
`snow.rs` caps particles at 400 and bounds each drift by the width of its ledge.
`sprites.rs` draws two pixel rows per terminal cell. The sleigh carries at most three reindeer
and eight falling presents. The visitor leaves when text occupies its route.

## Sessions and updates

`sessions.rs` sorts file metadata by modification time, reads at most 96 KiB from each candidate
transcript and streams the Codex title index. The exit hint uses the same lookup with a start-time
cutoff. `update.rs` caches versions separately from user settings. It checks versions in the
background and offers agent updates before the console enters raw mode.
