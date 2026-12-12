//! Attach hyperlinks to printed URLs and existing paths without replacing explicit OSC 8 links.

use crate::screen::{Flags, Grid, Hyperlink};
use regex::Regex;
use std::{path::PathBuf, sync::LazyLock};
use url::Url;
static LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"https?://[^\s<>"'\x60]+|[A-Za-z]:[\\/][^\s<>"'\x60|*?]+|(?:~|\.{1,2})?/[\w.@+~-]+(?:/[\w.@+~-]+)*(?::\d+){0,2}|[\w@+-][\w.@+-]*(?:/[\w.@+-]+)*\.\w{1,8}(?::\d+){0,2}"#).unwrap()
});
static LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?::\d+){1,2}$").unwrap());
fn trim(mut s: &str) -> &str {
    loop {
        let start = s.len();
        s = s.trim_end_matches(['.', ',', ';', ':', '!', '?', '}', '>', '\'', '"']);
        for (a, b) in [('(', ')'), ('[', ']')] {
            if s.ends_with(b) && s.matches(b).count() > s.matches(a).count() {
                s = &s[..s.len() - 1]
            }
        }
        if start == s.len() {
            return s;
        }
    }
}

fn file(s: &str) -> Option<String> {
    let s = LINE.replace(s, "");
    if (s.starts_with('/') && s.matches('/').count() == 1) || s.starts_with("//") || s.starts_with("\\\\") {
        return None;
    }
    let p = if let Some(p) = s.strip_prefix("~/") { std::env::home_dir()?.join(p) } else { PathBuf::from(s.as_ref()) };
    let p = std::path::absolute(p).ok()?;
    if !p.exists() {
        return None;
    }
    let mut u = Url::from_file_path(p).ok()?;
    if let Ok(d) = std::env::var("WSL_DISTRO_NAME") {
        u.set_host(Some("wsl.localhost")).ok()?;
        u.set_path(&format!("/{d}{}", u.path()))
    }
    Some(u.into())
}

pub fn scan(grid: &mut Grid) {
    // Map UTF-8 byte offsets back to display columns. Only wrapped URLs
    // require a second row, even on a very tall terminal.
    fn extract(row: &[crate::screen::Cell], text: &mut String, at: &mut Vec<usize>) {
        text.clear();
        at.clear();
        for (x, c) in row.iter().enumerate() {
            if c.flags.contains(Flags::WIDE_CHAR_SPACER) {
                continue;
            }
            text.push(if c.hyperlink().is_some() { ' ' } else { c.c });
            at.resize(text.len(), x);
        }
        at.push(row.len());
    }
    let (mut s, mut at) = (String::new(), vec![]);
    let (mut next, mut cols) = (String::new(), vec![]);
    for y in 0..grid.len() {
        if !grid[y].iter().any(|c| matches!(c.c, '.' | '/' | '\\')) {
            continue;
        }
        extract(&grid[y], &mut s, &mut at);
        for m in LINK.find_iter(&s) {
            let raw = trim(m.as_str());
            if raw.is_empty() {
                continue;
            }
            let start = at[m.start()];
            let end = at[m.start() + raw.len()];
            if grid[y][start].hyperlink().is_some() {
                continue;
            }
            let mut extra = None;
            let uri = if raw.starts_with("https://") || raw.starts_with("http://") {
                let mut uri = raw.to_owned();
                if end + 1 >= grid[y].len() && y + 1 < grid.len() {
                    extract(&grid[y + 1], &mut next, &mut cols)
                } else {
                    next.clear()
                }
                if !next.is_empty()
                    && let Some(word) = next.split_whitespace().next()
                    && word.chars().all(|c| c.is_ascii_alphanumeric() || "_%./?&=#~:@+,;-".contains(c))
                    && !word.starts_with("http")
                {
                    let i = next.len() - next.trim_start().len();
                    let more = trim(word);
                    uri.push_str(more);
                    extra = Some(cols[i]..cols[i + more.len()]);
                }
                uri
            } else {
                if s[..m.start()].ends_with(|ch: char| ch.is_alphanumeric() || "./~-_".contains(ch)) {
                    continue;
                }
                let Some(uri) = file(raw) else { continue };
                uri
            };
            let link = Hyperlink::new(Some(uri.as_str()), uri.clone());
            for c in &mut grid[y][start..end] {
                c.set_hyperlink(Some(link.clone()))
            }
            if let Some(range) = extra {
                for c in &mut grid[y + 1][range] {
                    c.set_hyperlink(Some(link.clone()))
                }
            }
        }
    }
}

#[test]
fn links() {
    let mut g: Grid = ["https://example.com/a", "  bc. Cargo.toml:12  "]
        .map(|s| s.chars().map(|c| crate::screen::Cell { c, ..Default::default() }).collect())
        .into();
    scan(&mut g);
    assert_eq!(g[1][2].hyperlink().unwrap().uri(), "https://example.com/abc");
    assert!(g[1][4].hyperlink().is_none());
    assert!(g[1][7].hyperlink().unwrap().uri().ends_with("/Cargo.toml"));
}
