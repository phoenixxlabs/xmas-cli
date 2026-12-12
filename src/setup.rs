//! First interactive launch and explicit reconfiguration.

use crate::{
    cli,
    config::{self, Config},
    style,
};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

pub fn saved_agent(file: &Value) -> Option<&str> {
    file["agent"].as_str().filter(|name| matches!(*name, "claude" | "codex"))
}

fn ask(input: &mut impl BufRead, prompt: &str, yes: &[&str], no: &[&str]) -> Result<bool> {
    loop {
        print!("{prompt} ");
        io::stdout().flush()?;
        let mut line = String::new();
        ensure!(input.read_line(&mut line)? > 0, "setup cancelled, no changes saved");
        let answer = line.trim().to_ascii_lowercase();
        if yes.contains(&answer.as_str()) {
            return Ok(true);
        }
        if no.contains(&answer.as_str()) {
            return Ok(false);
        }
        println!("Choose one of the listed options.");
    }
}

fn select(file: &mut Value, installed: (bool, bool), reset: bool, permissions: bool, input: &mut impl BufRead) -> Result<bool> {
    let agent = match installed {
        (false, false) => {
            eprintln!("xmas: install Claude Code or Codex, or set XMAS_CLAUDE_BIN or XMAS_CODEX_BIN.");
            return Ok(false);
        }
        (true, false) => "claude",
        (false, true) => "codex",
        (true, true) => {
            if !reset && let Some(saved) = saved_agent(file) {
                saved
            } else {
                println!("{}  Choose your default agent\n  1  Claude Code\n  2  Codex", style::brand());
                if ask(input, "Default agent [1/2]", &["1", "claude"], &["2", "codex"])? { "claude" } else { "codex" }
            }
        }
    };
    println!("{}  Default agent  {}", style::brand(), style::agent(agent));
    let agent = json!(agent);
    if reset || (permissions && !file["yolo"].is_boolean()) {
        println!("YOLO skips permission prompts for both agents and bypasses the Codex sandbox.");
        let yolo = ask(input, "Enable YOLO by default? [y/N]", &["y", "yes", "yolo"], &["", "n", "no", "safe"])?;
        file["yolo"] = json!(yolo);
    }
    file["agent"] = agent;
    Ok(true)
}

pub fn configure(file: &mut Value, c: &Config, reset: bool, permissions: bool) -> Result<bool> {
    let installed = (cli::binary("claude", c).is_some(), cli::binary("codex", c).is_some());
    if !select(file, installed, reset, permissions, &mut io::stdin().lock())? {
        return Ok(false);
    }
    config::save(&config::path(), &format!("{file:#}\n"))?;
    if !reset {
        println!("Change these settings with xmas --setup.");
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detection_and_choices() {
        for (available, agent) in [((true, false), "claude"), ((false, true), "codex")] {
            let mut file = json!({"extra":42});
            assert!(select(&mut file, available, false, true, &mut &b"\n"[..]).unwrap());
            assert_eq!(file, json!({"agent":agent,"yolo":false,"extra":42}));
        }
        let mut file = json!({});
        assert!(!select(&mut file, (false, false), false, true, &mut &b""[..]).unwrap());
        assert!(select(&mut file, (true, true), false, true, &mut &b"bad\n2\nmaybe\ny\n"[..]).unwrap());
        assert_eq!(file, json!({"agent":"codex","yolo":true}));
        assert!(select(&mut file, (true, true), true, true, &mut &b"1\nno\n"[..]).unwrap());
        assert_eq!(file, json!({"agent":"claude","yolo":false}));
    }

    #[test]
    fn preserve_preferences_and_cancel_cleanly() {
        let mut file = json!({"agent":"codex","extra":42});
        let original = file.clone();
        assert!(select(&mut file, (true, true), false, false, &mut &b""[..]).unwrap());
        assert_eq!(file, original);
        assert!(select(&mut file, (true, true), true, true, &mut &b"1\n"[..]).is_err());
        assert_eq!(file, original);
        assert!(select(&mut file, (true, true), false, true, &mut &b"y\n"[..]).unwrap());
        assert_eq!(file, json!({"agent":"codex","yolo":true,"extra":42}));
    }
}
