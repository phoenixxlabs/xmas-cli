//! Command dispatch and lifecycle for the xmas terminal wrapper.

mod cli;
mod config;
mod effects;
mod host;
mod input;
mod links;
mod platform;
mod release;
mod screen;
mod self_update;
mod sessions;
mod setup;
mod snow;
mod sprites;
mod style;
mod update;

use anyhow::Result;
use config::{Config, log};
use serde_json::json;
use std::{
    env,
    io::{self, IsTerminal},
    time::SystemTime,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn tty() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

fn defaults(words: &[String]) -> Result<i32> {
    let mut v = config::read()?;
    for s in words {
        match s.as_str() {
            "claude" | "codex" => v["agent"] = json!(s),
            "safe" | "yolo" => v["yolo"] = json!(s == "yolo"),
            _ => {
                eprintln!("xmas: unknown default '{s}', use claude, codex, safe or yolo");
                return Ok(2);
            }
        }
    }
    if !words.is_empty() {
        config::save(&config::path(), &format!("{v:#}\n"))?
    }
    let c = config::resolve(&v, None);
    println!(
        "agent         {}\npermissions   {}\nchange with xmas --xmas-default claude|codex safe|yolo",
        style::ice(if setup::saved_agent(&v).is_some() { &c.agent } else { "auto (choose on first launch)" }),
        style::ice(if c.yolo { "skipped (yolo)" } else { "asked (safe)" })
    );
    Ok(0)
}

fn doctor(c: &Config) -> i32 {
    let mut bad = false;
    let mut check = |label: &str, good: bool, info: String| {
        bad |= !good;
        println!("{:4} {label}  {info}", if good { "ok" } else { "FAIL" })
    };
    check("platform", true, format!("{} {}", env::consts::OS, env::consts::ARCH));
    check("defaults", true, format!("{}, permissions {}", c.agent, if c.yolo { "skipped" } else { "asked" }));
    let pty = portable_pty::native_pty_system().openpty(screen::Size::new((80, 24), false).pty());
    check("PTY", pty.is_ok(), pty.err().map(|e| e.to_string()).unwrap_or_default());
    for agent in ["claude", "codex"] {
        if let Some(bin) = cli::binary(agent, c) {
            let output = cli::command(&bin).arg("--version").output();
            check(
                agent,
                output.as_ref().is_ok_and(|o| o.status.success()),
                format!(
                    "{}  {}",
                    bin.display(),
                    output.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned()).unwrap_or_else(|e| e.to_string())
                ),
            )
        } else {
            check(agent, false, format!("not found, set XMAS_{}_BIN", agent.to_uppercase()))
        }
    }
    check("terminal", true, if tty() { format!("{:?}", crossterm::terminal::size()) } else { "not a TTY".into() });
    match config::winter(c) {
        Ok(p) => check("winter settings and theme", true, p.display().to_string()),
        Err(e) => check("winter settings and theme", false, e.to_string()),
    }
    check("config", config::read().is_ok(), config::path().display().to_string());
    i32::from(bad)
}

fn run() -> Result<i32> {
    let p = cli::Options::parse(env::args().skip(1));
    if let Some(path) = p.log.clone().or_else(|| env::var_os("XMAS_LOG").map(Into::into)) {
        let _ = config::LOG.set(path);
    }
    match p.action.as_str() {
        "help" => {
            style::help();
            return Ok(0);
        }
        "check-update" => return update::check(false),
        "update" => return update::check(true),
        "config" => {
            println!("{}", config::path().display());
            return Ok(0);
        }
        _ => (),
    }
    if let Some(words) = &p.defaults {
        return defaults(words);
    }
    let mut file = config::read()?;
    let mut c = p.config(&file, None);
    match p.action.as_str() {
        "version" | "doctor" => {
            println!("xmas {VERSION}");
            if let Some(s) = update::known(update::allowed(&c)) {
                println!("{s} is out, run xmas --xmas-update")
            }
            return Ok(if p.action == "doctor" { doctor(&c) } else { 0 });
        }
        "update-agents" => return update::agents(&c),
        _ => (),
    }
    if p.rest.first().is_some_and(|a| a == "sessions") {
        sessions::show(p.agent.as_deref(), &p.rest);
        return Ok(0);
    }
    let setup = p.action == "setup";
    if setup && !tty() {
        anyhow::bail!("setup needs an interactive terminal. Use xmas --xmas-default claude|codex safe|yolo in scripts.");
    }
    if setup || p.agent.is_none() {
        let missing = cli::binary(&c.agent, &c).is_none();
        let unconfigured = setup::saved_agent(&file).is_none();
        if missing && unconfigured && cli::binary("codex", &c).is_some() {
            c.agent = "codex".into();
        }
        let needs_setup = unconfigured || missing || (!file["yolo"].is_boolean() && p.yolo.is_none());
        if setup || (needs_setup && tty() && p.interactive(&c.agent)) {
            if !setup::configure(&mut file, &c, setup, p.yolo.is_none())? {
                return Ok(127);
            }
            if setup {
                return defaults(&[]);
            }
            c = p.config(&file, None);
        }
    }
    let agent = p.agent.as_ref().unwrap_or(&c.agent).clone();
    let Some(bin) = cli::binary(&agent, &c) else {
        eprintln!("xmas: could not find {agent}. Set XMAS_{}_BIN.", agent.to_uppercase());
        return Ok(127);
    };
    if !tty() || !p.interactive(&agent) {
        return match cli::command(&bin).args(&p.rest).status() {
            Ok(s) => Ok(s.code().unwrap_or(1)),
            Err(e) => {
                eprintln!("xmas: cannot run {}: {e}", bin.display());
                Ok(127)
            }
        };
    }
    let update = if !p.plain && update::allowed(&c) { update::background(&agent, &bin) } else { None };
    let settings = if agent == "claude" && c.claude.inject_settings && !p.no_settings {
        config::winter(&c).inspect_err(|e| log(e)).ok()
    } else {
        None
    };
    let args = p.args(&agent, &c, settings);
    let start = SystemTime::now();
    let code = host::run(&bin, &args, &p, c, &agent, update.as_deref())?;
    if !p.plain {
        sessions::hint(&agent, start)
    }
    if let Some(s) = update {
        println!("❄ xmas · {s} is out, update with xmas --xmas-update")
    }
    Ok(code)
}

fn main() {
    std::process::exit(run().unwrap_or_else(|e| {
        eprintln!("xmas: {e:#}");
        1
    }))
}
