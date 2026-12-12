//! Read session metadata from bounded file prefixes and stream the Codex title index.

use crate::{config::home, style};
use regex::Regex;
use serde_json::Value;
use std::{
    env,
    fs::File,
    io::{BufRead, BufReader, Read},
    path::Path,
    sync::LazyLock,
    time::{Duration, SystemTime},
};
use walkdir::WalkDir;

fn clip(s: &str) -> String {
    let mut s: String = s.split_whitespace().flat_map(|w| w.chars().chain([' '])).filter(|c| !c.is_control()).take(72).collect();
    s.truncate(s.trim_end().len());
    if s.chars().count() > 70 {
        s = s.chars().take(69).chain(['…']).collect()
    }
    s
}

fn metadata(p: &Path, claude: bool) -> (String, String) {
    let mut cwd = String::new();
    let mut title = String::new();
    let mut first = String::new();
    let mut data = vec![];
    if let Ok(f) = File::open(p) {
        let _ = f.take(96 * 1024).read_to_end(&mut data);
    }
    if !claude {
        static CWD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""cwd"\s*:\s*("(?:[^"\\]|\\.)*")"#).unwrap());
        if let Some(m) = CWD.captures(&String::from_utf8_lossy(&data)) {
            cwd = serde_json::from_str(&m[1]).unwrap_or_default()
        }
        return (cwd, title);
    }
    for line in data.split(|b| *b == b'\n') {
        let Ok(v) = serde_json::from_slice::<Value>(line) else {
            continue;
        };
        if cwd.is_empty() {
            cwd = v["cwd"].as_str().unwrap_or_default().into()
        }
        if title.is_empty()
            && let Some(s) = ["customTitle", "aiTitle", "title"].iter().find_map(|k| v[k].as_str())
        {
            title = clip(s)
        }
        if first.is_empty() && v["type"] == "user" && v["isMeta"] != true {
            let msg = &v["message"]["content"];
            if let Some(s) = msg.as_str().or_else(|| msg.as_array()?.iter().find(|x| x["type"] == "text")?["text"].as_str())
                && !s.starts_with('<')
            {
                first = clip(s)
            }
        }
        if !title.is_empty() && !cwd.is_empty() {
            break;
        }
    }
    (cwd, if title.is_empty() { first } else { title })
}

fn norm(s: &str) -> String {
    if cfg!(windows) {
        return s.replace('\\', "/").trim_end_matches('/').to_lowercase();
    }
    // macOS getcwd resolves /var and /tmp through /private, while the
    // agent may record the shorter spelling supplied by the shell.
    let path = s.trim_end_matches('/');
    if cfg!(target_os = "macos")
        && let Some(short) = path.strip_prefix("/private")
        && ["/var", "/tmp", "/etc"].iter().any(|root| Path::new(short).starts_with(root))
    {
        return short.into();
    }
    path.into()
}

struct Session {
    id: String,
    cwd: String,
    title: String,
    updated: SystemTime,
}

fn list(agent: &str, all: bool, limit: usize, since: SystemTime) -> Vec<Session> {
    static UUID: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^rollout-.*([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})$").unwrap());
    let claude = agent == "claude";
    let dir = home(agent);
    let mut files = vec![];
    let here = env::current_dir().unwrap_or_default().to_string_lossy().into_owned();
    let want = norm(&here);
    let encoded: String = want.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let matches_project = |dir: &std::ffi::OsStr| {
        let name = dir.to_string_lossy();
        name.starts_with(&encoded)
            || (cfg!(windows) && name.to_lowercase().starts_with(&encoded))
            || (cfg!(target_os = "macos") && name.strip_prefix("-private").is_some_and(|s| s.starts_with(&encoded)))
    };
    let walk = if claude { WalkDir::new(dir.join("projects")).min_depth(2).max_depth(2) } else { WalkDir::new(dir.join("sessions")) };
    for f in walk.into_iter().flatten() {
        if !f.file_type().is_file() || f.path().extension().is_none_or(|s| s != "jsonl") {
            continue;
        }
        if claude && !all && !f.path().parent().and_then(Path::file_name).is_some_and(matches_project) {
            continue;
        }
        if let Some(t) = f.metadata().ok().and_then(|m| m.modified().ok()).filter(|t| *t >= since) {
            files.push((t, f.into_path()))
        }
    }
    files.sort_unstable_by_key(|f| std::cmp::Reverse(f.0));
    let mut rows = vec![];
    for (updated, p) in files {
        let stem = p.file_stem().unwrap().to_string_lossy();
        let id = if claude {
            stem.into_owned()
        } else if let Some(m) = UUID.captures(&stem) {
            m[1].into()
        } else {
            continue;
        };
        let (cwd, title) = metadata(&p, claude);
        if !all && want != norm(&cwd) {
            continue;
        }
        rows.push(Session { id, cwd, title, updated });
        if rows.len() >= limit {
            break;
        }
    }
    if !claude
        && !rows.is_empty()
        && let Ok(f) = File::open(dir.join("session_index.jsonl"))
    {
        for line in BufReader::new(f).lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str::<Value>(&line)
                && let Some(name) = v["thread_name"].as_str()
                && let Some(row) = rows.iter_mut().find(|s| v["id"] == s.id)
            {
                row.title = clip(name)
            }
        }
    }
    rows
}

fn ago(t: SystemTime) -> String {
    let s = t.elapsed().unwrap_or_default().as_secs();
    match s {
        0..90 => "just now".into(),
        90..5400 => format!("{}m ago", (s + 30) / 60),
        5400..129600 => format!("{}h ago", (s + 1800) / 3600),
        _ => format!("{}d ago", (s + 43200) / 86400),
    }
}

pub fn show(which: Option<&str>, args: &[String]) {
    let all = args.iter().any(|s| s == "--all");
    let limit =
        args.windows(2).find(|a| matches!(a[0].as_str(), "-n" | "--limit")).and_then(|a| a[1].parse::<usize>().ok()).unwrap_or(20).max(1);
    for agent in ["claude", "codex"] {
        if which.is_some_and(|s| s != agent) {
            continue;
        }
        let location = if all { "all folders".into() } else { env::current_dir().unwrap_or_default().display().to_string() };
        println!(
            "{} · {} {}\n{}",
            style::brand(),
            style::agent(agent),
            style::frost(&format!("sessions in {location}")),
            style::frost(&"─".repeat(60))
        );
        let rows = list(agent, all, limit, SystemTime::UNIX_EPOCH);
        if rows.is_empty() {
            println!("  (no sessions)")
        }
        for s in rows {
            println!(
                "  {}  {}  {}  {}",
                style::ice(&s.id),
                style::frost(&format!("{:8}", ago(s.updated))),
                if s.title.is_empty() { style::frost("(untitled)") } else { style::snow(&s.title) },
                if all { style::frost(&s.cwd) } else { String::new() }
            )
        }
        println!("resume with  xmas --{agent} --resume <id>\n");
    }
    if !all {
        println!("--all for every folder, -n <count> for more")
    }
}

pub fn hint(agent: &str, start: SystemTime) {
    if let Some(s) = list(agent, false, 1, start - Duration::from_secs(2)).first() {
        println!(
            "\n{} · {agent} session  {}\n  {}\n\n  resume xmas --{agent} --resume {}\n  latest xmas --{agent} --continue\n  list   xmas --{agent} sessions\n",
            style::brand(),
            style::snow(&s.title),
            style::ice(&s.id),
            s.id
        )
    } else {
        println!("\n{} · nothing to resume (no messages sent)\n", style::brand())
    }
}
