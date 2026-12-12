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

xmas checks the PhoenixxLabs CDN and falls back to GitHub Releases. It accepts only
stable version tags with a single matching platform ZIP, a bounded size and a SHA-256 digest.
Agent version checks use the npm registry. Set `XMAS_NO_UPDATE_CHECK=1` to turn
off background checks. Run `xmas --update` for a fresh check without installing
anything. Run `xmas --xmas-update` to replace the active executable. It verifies
the archive against the size and SHA-256 digest from the release feed before
running the staged binary to check its version. This relies on the integrity of
the release feed. Agent installations require a separate confirmation.
