# Security policy

Send private reports to [PhoenixxLabs](mailto:phoenixx@phoenixxlabs.com) with the subject
**xmas-cli security report**. Include the xmas version, operating system, terminal, agent
version and a minimal reproduction using invented paths and values. Omit credentials,
session transcripts, private prompts and full environment dumps.

## Running an agent

First-run setup leaves permission bypass off when you press Enter. Existing saved
preferences still apply. YOLO (`-y`, `-b` or `--yolo`) skips permission prompts and
bypasses the Codex sandbox. Use `--safe` or set `"yolo": false` to keep agent controls.
Review agent-specific flags and settings separately. The wrapper forwards those to the agent.

Treat binary overrides, hyperlinks, file paths and clipboard requests as coming from the child
process. Use trusted executables. The session list can include your working directory and
parts of an initial user message.

## Updates

Version checks contact GitHub and the npm registry. Set `XMAS_NO_UPDATE_CHECK=1` to turn
off background checks. The explicit `--xmas-update` command opens the latest Windows
installer on GitHub. For a private release, the version check can use an existing GitHub
CLI login. Agent installations require a separate confirmation.
