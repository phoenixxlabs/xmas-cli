//! Separate wrapper flags from arguments owned by Claude Code and Codex.

use crate::config::{self, Config};
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Default)]
pub struct Options {
    pub agent: Option<String>,
    pub preset: Option<String>,
    pub yolo: Option<bool>,
    resume: Option<String>,
    last: bool,
    pub santa: bool,
    pub sleigh: bool,
    pub plain: bool,
    pub no_settings: bool,
    pub defaults: Option<Vec<String>>,
    pub action: String,
    pub rest: Vec<String>,
    pub log: Option<PathBuf>,
    effects: Vec<String>,
}

impl Options {
    pub fn parse(args: impl Iterator<Item = String>) -> Self {
        let mut a = args.peekable();
        let mut p = Self::default();
        while let Some(s) = a.next() {
            match s.as_str() {
                "--" => {
                    p.rest.extend(a);
                    break;
                }
                "--claude" | "--codex" => p.agent = Some(s[2..].into()),
                "--calm" | "--festive" | "--max" => p.preset = Some(s[2..].into()),
                "--update" => p.action = "check-update".into(),
                "--safe" => p.yolo = Some(false),
                "--yolo" | "-b" | "-y" => p.yolo = Some(true),
                "--setup" | "--xmas-setup" => p.action = "setup".into(),
                "--continue" | "--last" => p.last = true,
                "--resume" | "-r" => p.resume = Some(a.next_if(|v| !v.starts_with('-')).unwrap_or_default()),
                "--xmas-default" => {
                    let mut words = vec![];
                    while let Some(w) = a.next_if(|w| !w.starts_with('-')) {
                        words.push(w)
                    }
                    p.defaults = Some(words)
                }
                "--xmas-plain" => p.plain = true,
                "--xmas-no-settings" => p.no_settings = true,
                "--santa" => p.santa = true,
                "--sleigh" => p.sleigh = true,
                "--no-snow" | "--no-lights" | "--no-logo" | "--band" => p.effects.push(s),
                "--xmas-config" | "--xmas-update-agents" | "--xmas-update" | "--xmas-help" | "--xmas-version" | "--xmas-doctor" => {
                    p.action = s[7..].into()
                }
                "--xmas-log" => p.log = Some(config::home("xmas").join("xmas.log")),
                _ if s.starts_with("--xmas-log=") => p.log = Some(s[11..].into()),
                _ => p.rest.push(s),
            }
        }
        if p.agent.is_none() && matches!(&p.rest[..], [v] if matches!(v.as_str(), "help" | "-h" | "--help")) {
            p.action = "help".into()
        }
        p
    }

    pub fn config(&self, file: &serde_json::Value, preset: Option<&str>) -> Config {
        let mut c = config::resolve(file, preset.or(self.preset.as_deref()));
        for f in &self.effects {
            match f.as_str() {
                "--no-snow" => c.snow.enabled = false,
                "--no-lights" => c.lights.enabled = false,
                "--no-logo" => c.logo.enabled = false,
                "--band" => c.band.enabled = true,
                _ => (),
            }
        }
        c.flyby.enabled |= self.sleigh;
        c.visit.enabled |= self.santa;
        c
    }

    pub fn interactive(&self, agent: &str) -> bool {
        let claude = agent == "claude";
        let commands = if claude {
            "agents attach auth auto-mode doctor gateway import install logs mcp plugin plugins purge respawn rm setup-token stop kill ultrareview update upgrade"
        } else {
            "agents exec e review login logout mcp plugin app-server remote-control app completion update doctor sandbox debug apply a queue archive delete migrate-rollouts migrate-nfs-db unarchive cloud exec-server features help"
        };
        !self.rest.iter().any(|s| matches!(s.as_str(), "--print" | "-v" | "-V" | "--version" | "-h" | "--help") || (claude && s == "-p"))
            && !self.rest.first().is_some_and(|a| commands.split_whitespace().any(|s| s == a))
    }

    pub fn args(&self, agent: &str, c: &Config, settings: Option<PathBuf>) -> Vec<String> {
        let mut out = vec![];
        let has = |keys: &[&str]| self.rest.iter().any(|s| keys.contains(&s.split('=').next().unwrap()));
        let yolo = self.yolo.unwrap_or(c.yolo);
        if agent == "claude" {
            if let Some(p) = settings.filter(|_| !has(&["--settings"])) {
                out.extend(["--settings".into(), p.to_string_lossy().into_owned()]);
            }
            if yolo && !has(&["--dangerously-skip-permissions", "--permission-mode"]) {
                out.push("--dangerously-skip-permissions".into())
            }
            if self.last {
                out.push("--continue".into())
            } else if let Some(id) = &self.resume {
                out.push("--resume".into());
                if !id.is_empty() {
                    out.push(id.clone())
                }
            }
        } else {
            if yolo && !has(&["--dangerously-bypass-approvals-and-sandbox", "--yolo", "-a", "--ask-for-approval", "-s", "--sandbox"]) {
                out.push("--dangerously-bypass-approvals-and-sandbox".into())
            }
            if env::var_os("ZELLIJ").is_some()
                && !has(&["--no-alt-screen"])
                && !self.rest.iter().any(|s| s.starts_with("tui.alternate_screen"))
            {
                out.extend(["-c".into(), "tui.alternate_screen=\"always\"".into()])
            }
            let sub = self.rest.iter().find(|s| !s.starts_with('-')).map(String::as_str);
            if !matches!(sub, Some("resume" | "fork")) && (self.last || self.resume.is_some()) {
                out.push("resume".into());
                if self.last {
                    out.push("--last".into())
                } else if let Some(id) = &self.resume
                    && !id.is_empty()
                {
                    out.push(id.clone())
                }
            }
        }
        out.extend(self.rest.clone());
        out
    }
}

fn executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    path.is_file()
}

pub fn binary(agent: &str, c: &Config) -> Option<PathBuf> {
    let configured = if agent == "claude" { &c.claude.bin } else { &c.codex.bin };
    for p in [env::var_os(format!("XMAS_{}_BIN", agent.to_uppercase())).map(PathBuf::from), configured.clone()].into_iter().flatten() {
        if p.is_file() {
            return Some(p);
        }
    }
    let mut dirs: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect();
    if cfg!(windows) {
        if let Some(dir) = env::var_os("APPDATA") {
            dirs.push(PathBuf::from(dir).join("npm"))
        }
        if let Some(dir) = env::var_os("LOCALAPPDATA") {
            dirs.push(PathBuf::from(dir).join("Programs/OpenAI/Codex/bin"))
        }
    }
    let mut fallback = None;
    for dir in dirs {
        if !cfg!(windows) {
            let p = dir.join(agent);
            if executable(&p) {
                return Some(p);
            }
            continue;
        }
        let p = dir.join(format!("{agent}.exe"));
        if p.is_file() {
            return Some(p);
        }
        let native = dir.join(if agent == "claude" {
            "node_modules/@anthropic-ai/claude-code/bin/claude.exe"
        } else {
            "node_modules/@openai/codex/bin/codex.js"
        });
        if native.is_file() {
            if agent == "claude" {
                return Some(native);
            }
            fallback.get_or_insert(native);
        }
        let cmd = dir.join(format!("{agent}.cmd"));
        if cmd.is_file() {
            fallback.get_or_insert(cmd);
        }
    }
    fallback
}

pub fn command(bin: &Path) -> Command {
    if matches!(bin.extension().and_then(|s| s.to_str()), Some("js" | "mjs" | "cjs")) {
        let mut cmd = Command::new("node");
        cmd.arg(bin);
        cmd
    } else {
        Command::new(bin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(s: &str) -> Options {
        Options::parse(s.split_whitespace().map(String::from))
    }

    #[test]
    fn routing() {
        for s in ["auth", "mcp list", "-p hi", "--version"] {
            assert!(!parse(s).interactive("claude"))
        }
        for s in ["-p profile", "resume", "fork"] {
            assert!(parse(s).interactive("codex"))
        }
        assert!(!parse("exec hi").interactive("codex"));
        assert_eq!(parse("--update").action, "check-update");
        assert_eq!(parse("--xmas-update").action, "update");
        assert_eq!(parse("--xmas-update-agents").action, "update-agents");
        assert_eq!(parse("-- --update").rest, ["--update"]);
        assert_eq!(parse("-- --safe --max").rest, ["--safe", "--max"]);
    }

    #[test]
    fn launch() {
        let c = config::resolve(&serde_json::json!({}), None);
        assert!(!parse("").args("codex", &c, None).iter().any(|s| s.starts_with("--dangerously")));
        assert!(!parse("--safe").args("codex", &c, None).iter().any(|s| s.starts_with("--dangerously")));
        assert_eq!(parse("--safe --resume abc").args("claude", &c, None), ["--resume", "abc"]);
        assert_eq!(
            parse("--yolo --last --settings foo").args("claude", &c, Some("x".into())),
            ["--dangerously-skip-permissions", "--continue", "--settings", "foo"]
        );
        assert!(parse("--last").args("codex", &c, None).ends_with(&["resume".into(), "--last".into()]));
        assert!(!parse("-b --sandbox read-only").args("codex", &c, None).iter().any(|s| s.starts_with("--dangerously")));
    }

    #[test]
    fn one_run_permissions() {
        for (agent, bypass) in [("claude", "--dangerously-skip-permissions"), ("codex", "--dangerously-bypass-approvals-and-sandbox")] {
            for saved in [true, false] {
                let c = config::resolve(&serde_json::json!({"yolo":saved}), None);
                let uses = |args: &str| parse(args).args(agent, &c, None).iter().any(|a| a == bypass);
                assert_eq!(uses(""), saved);
                assert!(!uses("-b --safe"));
                for flag in ["-b", "-y", "--yolo"] {
                    let opts = parse(&format!("--{agent} {flag}"));
                    assert_eq!(opts.agent.as_deref(), Some(agent));
                    assert!(opts.rest.is_empty());
                    assert!(opts.args(agent, &c, None).iter().any(|a| a == bypass));
                }
            }
        }
        assert_eq!(parse("-- -b -y").rest, ["-b", "-y"]);
    }
}
