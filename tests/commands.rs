use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};
fn cmd(dir: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_xmas"));
    c.current_dir(dir).env("XMAS_HOME", dir).env("CLAUDE_CONFIG_DIR", dir).env("CODEX_HOME", dir).env("XMAS_NO_UPDATE_CHECK", "1");
    c
}
#[test]
fn defaults() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    let path = d.join("config.json");
    fs::write(&path, "{").unwrap();
    assert!(!cmd(d).args(["--xmas-default", "safe"]).output().unwrap().status.success());
    assert_eq!(fs::read_to_string(&path).unwrap(), "{");
    fs::write(&path, r#"{"snow":{"wind":2},"extra":42}"#).unwrap();
    assert!(cmd(d).args(["--xmas-default", "codex", "safe"]).output().unwrap().status.success());
    let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(saved, json!({"snow":{"wind":2},"extra":42,"agent":"codex","yolo":false}));
    assert_eq!(cmd(d).args(["--xmas-default", "bad"]).output().unwrap().status.code(), Some(2));
}
#[test]
fn sessions() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    let current = d.display().to_string();
    let name: String = current.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let dir = d.join("projects").join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("one.jsonl"),
        format!(
            "garbage\n{}\n{}",
            json!({"cwd":current,"type":"user","message":{"content":[{"type":"text","text":"First question"}]}}),
            json!({"customTitle":"Saved title"})
        ),
    )
    .unwrap();
    fs::write(dir.join("two.jsonl"), r#"{"cwd":"elsewhere","title":"Other folder"}"#).unwrap();
    let id = "a1234567-1234-abcd-1234-123456789012";
    fs::create_dir(d.join("sessions")).unwrap();
    fs::write(
        d.join("sessions").join(format!("rollout-date-{id}.jsonl")),
        format!("{}{}", json!({"payload":{"cwd":current}}), "x".repeat(100000)),
    )
    .unwrap();
    fs::write(d.join("session_index.jsonl"), json!({"id":id,"thread_name":"Thread title"}).to_string()).unwrap();
    let output = |args: &[&str]| String::from_utf8(cmd(d).args(args).output().unwrap().stdout).unwrap();
    let here = output(&["sessions"]);
    assert!(here.contains("Saved title") && here.contains("Thread title") && !here.contains("Other folder"), "{here}");
    let all = output(&["--claude", "sessions", "--all"]);
    assert!(all.contains("Other folder") && !all.contains(id));
}
#[test]
fn pipes() {
    let d = tempfile::tempdir().unwrap();
    let r = cmd(d.path()).env("XMAS_CLAUDE_BIN", env!("CARGO_BIN_EXE_xmas")).args(["--claude", "--", "--xmas-version"]).output().unwrap();
    assert!(r.status.success());
    assert_eq!(String::from_utf8(r.stdout).unwrap().trim(), concat!("xmas ", env!("CARGO_PKG_VERSION")));
}
