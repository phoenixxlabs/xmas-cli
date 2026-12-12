//! Cache daily version checks and offer agent updates before entering raw mode.

use crate::{
    VERSION, cli,
    config::{self, Config},
    tty,
};
use regex::Regex;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    process::Command,
    sync::LazyLock,
    time::Duration,
};
fn version(s: &str) -> Option<&str> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9]+\.[0-9]+\.[0-9]+").unwrap());
    RE.find(s).map(|m| m.as_str())
}

fn newer(a: &str, b: &str) -> bool {
    fn parse(s: &str) -> Option<[u32; 3]> {
        let mut parts = version(s)?.split('.');
        Some([parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?])
    }
    matches!((parse(a), parse(b)), (Some(a), Some(b)) if a > b)
}

pub fn allowed(c: &Config) -> bool {
    c.update_check && env::var_os("CI").is_none() && env::var_os("XMAS_NO_UPDATE_CHECK").is_none()
}

fn read(name: &str) -> Value {
    fs::read(config::home("xmas").join(name))
        .ok()
        .and_then(|s| serde_json::from_slice::<Value>(&s).ok())
        .filter(Value::is_object)
        .unwrap_or(json!({}))
}

fn save(name: &str, v: &Value) {
    let _ = config::save(&config::home("xmas").join(name), &v.to_string());
}

fn stale(v: &Value) -> bool {
    chrono::Utc::now().timestamp_millis().saturating_sub(v["checkedAt"].as_i64().unwrap_or_default()) >= 86_400_000
}

fn get(url: &str) -> Option<String> {
    ureq::get(url)
        .config()
        .timeout_global(Some(Duration::from_secs(4)))
        .build()
        .call()
        .ok()?
        .body_mut()
        .with_config()
        .limit(512 * 1024)
        .read_to_string()
        .ok()
}

pub fn known(refresh: bool) -> Option<String> {
    let mut v = read("update.json");
    if refresh
        && stale(&v)
        && let Some(s) = get("https://raw.githubusercontent.com/phoenixxlabs/xmas-cli/main/Cargo.toml")
        && let Some(latest) = s.lines().find(|l| l.starts_with("version =")).and_then(version)
    {
        v = json!({"latest": latest, "checkedAt": chrono::Utc::now().timestamp_millis()});
        save("update.json", &v);
    }
    v["latest"].as_str().filter(|s| newer(s, VERSION)).map(String::from)
}

fn refresh_agent(agent: &str, bin: &Path, force: bool) {
    let mut cache = read("agents.json");
    if !force && !stale(&cache[agent]) {
        return;
    }
    let package = if agent == "claude" { "@anthropic-ai/claude-code" } else { "@openai/codex" };
    let Some(data) = get(&format!("https://registry.npmjs.org/{package}/latest")) else {
        return;
    };
    let Ok(v) = serde_json::from_str::<Value>(&data) else {
        return;
    };
    let Some(latest) = v["version"].as_str().and_then(version) else {
        return;
    };
    let Ok(out) = cli::command(bin).arg("--version").output() else {
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    if let Some(installed) = version(&text) {
        cache[agent] = json!({
            "checkedAt": chrono::Utc::now().timestamp_millis(),
            "latest": latest,
            "installed": installed,
            "declined": cache[agent]["declined"],
        });
        save("agents.json", &cache);
    }
}

fn offer(agent: &str, bin: &Path) {
    if !tty() {
        return;
    }
    let mut cache = read("agents.json");
    let entry = &cache[agent];
    let (Some(latest), Some(installed)) = (entry["latest"].as_str(), entry["installed"].as_str()) else {
        return;
    };
    if !newer(latest, installed) || entry["declined"] == latest {
        return;
    }
    let path = bin.to_string_lossy().replace('\\', "/").to_lowercase();
    print!("❄ xmas · {agent} {latest} is out (you have {installed}). ");
    let mut cmd = if agent == "claude" {
        let mut c = cli::command(bin);
        c.arg("update");
        Some(c)
    } else if path.contains("/node_modules/@openai/codex/") || path.ends_with("/npm/codex.cmd") || path.ends_with("/npm/codex") {
        let mut c = Command::new(if cfg!(windows) { "npm.cmd" } else { "npm" });
        c.args(["install", "-g", "@openai/codex@latest"]);
        Some(c)
    } else {
        None
    };
    if let Some(cmd) = cmd.as_mut() {
        print!("update now? [y/N] ");
        let _ = io::stdout().flush();
        let mut s = String::new();
        if io::stdin().read_line(&mut s).is_ok() && matches!(s.trim().to_lowercase().as_str(), "y" | "yes") {
            if cmd.status().is_ok_and(|s| s.success()) {
                refresh_agent(agent, bin, true)
            } else {
                eprintln!("xmas: updating {agent} failed")
            }
            return;
        }
    } else {
        println!("Update it with the original installer.")
    }
    cache[agent]["declined"] = entry["latest"].clone();
    save("agents.json", &cache);
}

pub fn background(agent: &str, bin: &Path) -> Option<String> {
    offer(agent, bin);
    let latest = known(false);
    let agent = agent.to_owned();
    let bin = bin.to_owned();
    std::thread::spawn(move || {
        known(true);
        refresh_agent(&agent, &bin, false);
    });
    latest
}

pub fn install(c: &Config) -> anyhow::Result<i32> {
    let status =
        Command::new("cargo").args(["install", "--locked", "--git", env!("CARGO_PKG_REPOSITORY"), "--bin", "xmas", "--force"]).status()?;
    if !status.success() {
        return Ok(1);
    }
    for a in ["claude", "codex"] {
        if let Some(bin) = cli::binary(a, c) {
            refresh_agent(a, &bin, true);
            offer(a, &bin)
        }
    }
    Ok(0)
}

#[test]
fn versions() {
    assert!(newer("v1.10.1", "1.9.9"));
    assert!(!newer("foo", "1.0.0"));
    assert_eq!(version("codex-cli 0.90.1"), Some("0.90.1"))
}
