//! Route raw input while preserving sequences that span reads and treating paste as opaque.

use crate::{config::Config, screen::Grid};
use std::time::{Duration, Instant};
#[derive(Default)]
pub struct Router {
    pub scroll_delta: i32,
    pending: Vec<u8>,
    paste: bool,
    release: bool,
    deadline: Option<Instant>,
}

impl Router {
    pub fn timeout(&mut self) -> Vec<u8> {
        if !self.paste && self.deadline.is_some_and(|t| Instant::now() >= t) {
            self.deadline = None;
            std::mem::take(&mut self.pending)
        } else {
            vec![]
        }
    }

    pub fn feed(&mut self, data: &[u8], cfg: &Config, grid: &Grid, top: usize, focus: bool, local_scroll: bool) -> (Vec<u8>, Vec<String>) {
        self.scroll_delta = 0;
        let mut bytes = std::mem::take(&mut self.pending);
        bytes.extend(data);
        let mut b = &bytes[..];
        let mut out = vec![];
        let mut actions = vec![];
        while !b.is_empty() {
            if b[0] != 27 {
                out.push(b[0]);
                b = &b[1..];
                continue;
            }
            if self.paste {
                let end = b"\x1b[201~";
                if b.starts_with(end) {
                    self.paste = false;
                    out.extend(end);
                    b = &b[6..]
                } else if end.starts_with(b) {
                    break;
                } else {
                    out.push(27);
                    b = &b[1..]
                }
                continue;
            }
            if b.len() < 2 {
                break;
            }
            let len = match b[1] {
                b'[' => match b[2..].iter().position(|c| !(32..64).contains(c)) {
                    Some(i) => 3 + i,
                    None if b.len() < 128 => break,
                    None => 2,
                },
                b'O' if b.len() < 3 => break,
                b'O' => 3,
                _ => 2,
            };
            let seq = &b[..len];
            b = &b[len..];
            match seq {
                b"\x1b[200~" => self.paste = true,
                b"\x1b[I" | b"\x1b[O" if !focus => continue,
                [27, key] => {
                    if let Some((name, _)) = cfg.hotkeys.iter().find(|(_, v)| hotkey(v) == Some(*key)) {
                        actions.push(name.clone());
                        continue;
                    }
                }
                [27, b'[', b'<', params @ .., end @ (b'M' | b'm')] => {
                    let parts: Vec<_> = String::from_utf8_lossy(params).split(';').filter_map(|p| p.parse::<usize>().ok()).collect();
                    if let [flags, x, y] = parts[..] {
                        if *end == b'm' && self.release {
                            self.release = false;
                            continue;
                        }
                        if y <= top || y > grid.len() || x == 0 {
                            continue;
                        }
                        if flags & 115 == 16
                            && *end == b'M'
                            && let Some(link) = grid[y - 1].get(x - 1).and_then(|c| c.hyperlink())
                            && ["file://", "https://", "http://", "mailto:"].iter().any(|p| link.uri().starts_with(p))
                        {
                            let _ = open::that_detached(link.uri());
                            self.release = true;
                            continue;
                        }
                        if local_scroll {
                            if *end == b'M' {
                                self.scroll_delta += match flags & 0xc3 {
                                    64 => 3,
                                    65 => -3,
                                    _ => 0,
                                };
                            }
                            continue;
                        }
                        out.extend(format!("\x1b[<{flags};{x};{}{}", y - top, *end as char).bytes());
                        continue;
                    }
                }
                _ => (),
            }
            out.extend(seq);
        }
        self.pending.extend(b);
        self.deadline = Some(Instant::now() + Duration::from_millis(15));
        (out, actions)
    }
}

fn hotkey(s: &str) -> Option<u8> {
    let s = s.to_ascii_lowercase();
    let mut parts: Vec<_> = s.split('+').map(str::trim).collect();
    let key = parts.pop()?;
    if !parts.contains(&"alt") || key.len() != 1 {
        return None;
    }
    Some(key.as_bytes()[0] & if parts.contains(&"ctrl") { 31 } else { 255 })
}

#[test]
fn chunks() {
    let mut r = Router::default();
    let cfg = crate::config::resolve(&serde_json::json!({}), None);
    let mut route = |b: &[u8]| r.feed(b, &cfg, &vec![vec![]; 10], 1, false, false);
    assert!(route(b"\x1b[").0.is_empty());
    assert_eq!(route(b"200~\x1b\x13\x1b[20").0, b"\x1b[200~\x1b\x13");
    assert_eq!(route(b"1~\x1b\x13"), (b"\x1b[201~".to_vec(), vec!["snow".into()]));
    assert_eq!(route(b"\x1b[I\x1b[<0;1;1M\x1b[<0;3;5m").0, b"\x1b[<0;3;4m");
}

#[test]
fn wheel_input_respects_the_owner_and_banner() {
    let mut r = Router::default();
    let cfg = crate::config::resolve(&serde_json::json!({}), None);
    let grid = vec![vec![]; 10];
    assert!(r.feed(b"\x1b[<64;", &cfg, &grid, 1, false, true).0.is_empty());
    assert_eq!(r.scroll_delta, 0);
    assert!(r.feed(b"4;7M\x1b[<64;4;7m", &cfg, &grid, 1, false, true).0.is_empty());
    assert_eq!(r.scroll_delta, 3);
    assert!(r.feed(b"\x1b[<64;4;1M\x1b[<65;4;7M", &cfg, &grid, 1, false, true).0.is_empty());
    assert_eq!(r.scroll_delta, -3);
    assert_eq!(r.feed(b"\x1b[<64;4;7M", &cfg, &grid, 1, false, false).0, b"\x1b[<64;4;6M");
    assert_eq!(r.scroll_delta, 0);
}
