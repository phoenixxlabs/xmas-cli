//! Find stable screen landmarks once per child update, then compose animation frames.

use crate::{
    cli::Options,
    config::{Config, log},
    screen::*,
    snow::Snow,
    sprites::Sprites,
};
use chrono::{Datelike, Local, NaiveDate};
use regex::Regex;
use std::sync::LazyLock;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub const BULBS: [u32; 4] = [0xff4d5e, 0x46d68c, 0xffd166, 0x6cc4ff];
const WIRE: u32 = 0x3b5875;
pub fn mix(a: u32, b: u32, v: f64) -> u32 {
    [0, 8, 16]
        .into_iter()
        .map(|s| {
            let x = ((a >> s) & 255u32) as f64;
            let y = ((b >> s) & 255u32) as f64;
            ((x + (y - x) * v).round() as u32) << s
        })
        .sum()
}

#[derive(Default)]
pub struct Scene {
    pub rules: Vec<(usize, usize, usize)>,
    pub floor: usize,
    working: bool,
}

impl Scene {
    pub fn ledge(&self, x: usize, y: usize) -> bool {
        self.rules.iter().any(|&(r, a, b)| r == y && x >= a && x < b)
    }

    fn scan(g: &mut Grid, c: &Config) -> Self {
        let h = g.len();
        let w = g[0].len();
        let mut scene = Self { floor: h, ..Default::default() };
        let mut wide = None;
        let mut prompt = None;
        let mut composer = None;
        let mut text = String::with_capacity(w);
        let mut head = None; // first row of the Claude mascot
        for y in 0..h {
            text.clear();
            text.extend(g[y].iter().map(|c| c.c));
            if text.trim_start().starts_with('›') && y + 12 >= h {
                composer = Some(y.max(1))
            }
            // Classify the entire row before registering a wire or snow ledge.
            // Column gaps, box joints and inline text belong to the output.
            let s = text.trim_start_matches(' ');
            if s.starts_with('─') {
                let start = text.len() - s.len();
                let rule = s.trim_end_matches(' ');
                let width = rule.chars().count();
                if width >= 20 && width * 10 >= w * 9 && rule.chars().all(|ch| ch == '─') {
                    scene.rules.push((y, start, start + width));
                    prompt = Some(match wide {
                        Some(prev) if y - prev <= 14 => prev,
                        None if h - y <= 4 && y >= 2 => y - 2,
                        _ => y,
                    });
                    wide = Some(y)
                }
            }
            let s = text.trim_start();
            scene.working |= s.contains("esc to interrupt")
                || (s.starts_with(['✻', '✽', '✶', '✳', '✢', '✺', '·', '*']) && s.contains("…") && s.chars().nth(1) == Some(' '));
            if c.words.enabled && s.contains(" for ") {
                words(&mut g[y], &text)
            }
            if c.logo.enabled {
                if let Some((prev, x)) = head
                    && y == prev + 1
                    && let Some(pos) = text.find("▝▜██████▀")
                {
                    let m = text[..pos].chars().count();
                    if m.abs_diff(x) <= 2 {
                        for (r, row) in g.iter_mut().enumerate().skip(prev).take(3) {
                            for cell in &mut row[m.min(x)..(m + 9).max(x + 7)] {
                                if "▐▛▜▝▘▖▗▌▀▄█▙▟▞▚".contains(cell.c) {
                                    cell.fg = rgb(if r == prev { 0xf5f9ff } else { 0xd7263d })
                                }
                            }
                        }
                        if prev > 0 && g[prev - 1][x + 1..x + 7].iter().all(blank) {
                            for (i, ch) in "▗▄▄▄▖•".chars().enumerate() {
                                put(&mut g[prev - 1][x + 1 + i], ch, if i == 5 { 0xf5f9ff } else { 0xd7263d })
                            }
                        }
                    }
                }
                if let Some(pos) = text.find("▐▛███▛█") {
                    head = Some((y, text[..pos].chars().count()))
                }
            }
        }
        scene.floor = prompt.map(|y| y + 1).or(composer).unwrap_or(h);
        scene
    }
}

fn words(row: &mut [Cell], s: &str) {
    static DONE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^ *[✻✽✶✳✢✺·*] +([A-Z][A-Za-z]{2,})( for [0-9]+(?:h [0-9]+m|m [0-9]+s|s)\b)").unwrap());
    let Some(m) = DONE.captures(s) else { return };
    let verb = m.get(1).unwrap();
    let x = s[..verb.start()].chars().count();
    let n = verb.len();
    let hash = s[verb.end()..].encode_utf16().fold(0u32, |v, ch| v.wrapping_mul(31).wrapping_add(ch as u32));
    let word = [
        // Keep the choice stable across animation frames.
        "Sleighed",
        "Caroled",
        "Wrapped",
        "Frosted",
        "Tinseled",
        "Mulled",
        "Trimmed",
        "Toasted",
        "Gingerbreaded",
        "Snowed",
    ][hash as usize % 10];
    let end = row.iter().rposition(|c| !blank(c)).unwrap_or(0) + 1;
    if end + word.len() > row.len() + n {
        return;
    }
    let style = row[x].clone();
    if word.len() > n {
        row[x..].rotate_right(word.len() - n)
    } else {
        row[x..].rotate_left(n - word.len());
        let len = row.len();
        row[len - (n - word.len())..].fill(Cell::default())
    }
    for (c, ch) in row[x..].iter_mut().zip(word.chars()) {
        c.clone_from(&style);
        c.c = ch
    }
}

fn lights(g: &mut Grid, scene: &Scene, t: f64, sp: usize) {
    for &(y, a, b) in &scene.rules {
        for (i, c) in g[y][a..b].iter_mut().enumerate() {
            c.fg = rgb(WIRE);
            if !(sp / 2..=sp / 2 + 1).contains(&(i % sp)) {
                continue;
            }
            let n = i / sp;
            let level = if scene.working {
                ((a + i) as f64 * 0.42 - (t * 12.).floor() / 12. * 7.).sin().max(0.).powi(2)
            } else {
                0.5 + 0.5 * ((t * 4.).floor() * 0.375 + n as f64 * 2.3 + y as f64 * 0.7).sin()
            };
            c.fg = rgb(mix(WIRE, BULBS[n % 4], 0.45 + 0.55 * (level * 4.).round() / 4.));
            c.flags.insert(Flags::BOLD);
            if c.c == '─' {
                c.c = '━'
            }
        }
    }
}

fn countdown(today: NaiveDate) -> String {
    let mut day = NaiveDate::from_ymd_opt(today.year(), 12, 25).unwrap();
    if today > day {
        day = day.with_year(today.year() + 1).unwrap()
    }
    match (day - today).num_days() {
        0 => "Merry Christmas".into(),
        1 => "Christmas is tomorrow".into(),
        d => format!("{d} days to Christmas"),
    }
}

fn label(row: &mut [Cell], mut x: usize, s: &str, toast: bool) {
    for ch in s.chars() {
        let Some(w) = ch.width() else { continue };
        if x + w > row.len() {
            break;
        }
        if w == 0 {
            if x > 0 {
                row[x - 1].push_zerowidth(ch)
            }
            continue;
        }
        put(&mut row[x], ch, 0xeaf6ff);
        if toast {
            row[x].bg = rgb(0x16364f)
        }
        if w == 2 {
            row[x].flags.insert(Flags::WIDE_CHAR);
            row[x + 1] = Cell::default();
            row[x + 1].flags.insert(Flags::WIDE_CHAR_SPACER)
        }
        x += w
    }
}

fn band(row: &mut [Cell], t: f64, s: &str) {
    let text = format!(" {} ", s.replace("{countdown}", &countdown(Local::now().date_naive())));
    let text = if text.width() > row.len()
        && let Some(title) = s.strip_suffix(" \u{b7} {countdown}")
    {
        format!(" {title} ")
    } else {
        text
    };
    let start = row.len().saturating_sub(text.width()) / 2;
    for (x, c) in row.iter_mut().enumerate() {
        if x % 6 == 3 {
            let n = x / 6;
            let level = 0.65 + 0.35 * ((t * 4.).floor() * 0.375 + n as f64 * 2.3).sin();
            put(c, '━', mix(WIRE, BULBS[n % 4], level));
            c.flags.insert(Flags::BOLD)
        } else {
            put(c, '─', WIRE)
        }
    }
    label(row, start, &text, false)
}

#[derive(Default)]
struct Mark {
    art: Vec<(usize, usize, char, u8)>,
    text_spans: Vec<std::ops::Range<usize>>,
    live: bool,
    bounds: (usize, usize, usize, usize),
    size: (usize, usize),
}

impl Mark {
    fn capture(&mut self, g: &Grid) {
        // Measure before snow or sprites are drawn so they can't move the logo.
        self.text_spans.clear();
        let dot = |c: &Cell| ('⠁'..='⣿').contains(&c.c);
        let text = |c: &Cell| !blank(c) && !dot(c);
        self.text_spans.extend(g.iter().map(|row| {
            let Some(first) = row.iter().position(text) else { return 0..0 };
            first..row.iter().rposition(text).unwrap() + 1
        }));
        self.live = false;
        let w = g[0].len();
        let h = g.len();
        let mut start = 0;
        let mut count = 0;
        for y in 0..=h {
            let n = g.get(y).map_or(0, |r| r.iter().filter(|c| dot(c)).count());
            if n >= 10 {
                count += n;
                continue;
            }
            if y >= start + 6 && (!self.live || count > self.art.len()) {
                self.live = true;
                // Include sparse tips of the knot, which have fewer than ten cells.
                let tip = if start > 0 { g[start - 1].iter().filter(|c| dot(c)).count() } else { 0 };
                let start = start - usize::from(tip > 0);
                let y = y + usize::from(n > 0);
                // Text can erase part of the live knot. Retain its full silhouette
                // if all remaining dots still match the cached positions.
                if self.size == (w, h) && self.bounds.1 <= start && y <= self.bounds.3 {
                    let matching = self
                        .art
                        .iter()
                        .filter(|&&(x, r, ch, _)| {
                            let row = self.bounds.1 + r;
                            (start..y).contains(&row) && g[row][x].c == ch
                        })
                        .count();
                    if matching == tip + count + n {
                        return;
                    }
                }
                self.art.clear();
                let mut left = w;
                let mut right = 0;
                for (r, row) in g[start..y].iter().enumerate() {
                    for (x, c) in row.iter().enumerate() {
                        if dot(c) {
                            left = left.min(x);
                            right = right.max(x + 1);
                            // Cache the pine shading and light positions once per capture.
                            let seed = (x + 5 * r) % 13;
                            let tint = if seed == 0 && (c.c as u8).count_ones() >= 5 {
                                3 + ((x / 3 + r) % 4) as u8
                            } else if r == 0 || (r > 0 && !dot(&g[start + r - 1][x])) {
                                2
                            } else {
                                (seed % 2) as u8
                            };
                            self.art.push((x, r, c.c, tint))
                        }
                    }
                }
                self.bounds = (left, start, right, y);
                self.size = (w, h)
            }
            count = 0;
            start = y + 1
        }
        // A few visible rows may remain after output crosses the logo.
        if !self.live && self.size == (w, h) {
            self.live = self.art.iter().any(|&(x, r, ch, _)| g[self.bounds.1 + r][x].c == ch);
        }
    }

    fn position(&self, g: &Grid) -> Option<(usize, usize)> {
        if self.art.is_empty() {
            return None;
        }
        let (a, b, x, y) = self.bounds;
        let offset = |lo: usize, hi: usize, old: usize, len: usize| {
            let free = len.checked_sub(hi - lo)?;
            Some(if len != old && lo.abs_diff(old - hi) <= 2 { free / 2 } else { lo.min(free) })
        };
        Some((offset(a, x, self.size.0, g[0].len())?, offset(b, y, self.size.1, g.len())?))
    }

    fn paint(&self, cell: &mut Cell, x: usize, y: usize, ch: char, color: u32, logo_pixel: bool) {
        // One terminal cell can carry only one glyph. Keep output (including
        // spaces between words) and show the artwork as a muted background.
        if logo_pixel || (blank(cell) && !self.text_spans.get(y).is_some_and(|span| span.contains(&x))) {
            put(cell, ch, color);
        } else if cell.bg == Cell::default().bg && !cell.flags.intersects(Flags::INVERSE | Flags::HIDDEN) {
            cell.bg = rgb(mix(0x080b10, color, 0.32));
        }
    }

    fn draw_hat(&self, g: &mut Grid, floor: usize) {
        let Some((left, top)) = self.position(g) else { return };
        let width = self.bounds.2 - self.bounds.0;
        // Seat the cuff over the second row of the knot.
        if width >= 24 && top >= 5 && top + 1 < floor {
            let start = (left + width / 2 - 9).min(g[0].len() - 24);
            self.hat(&mut g[top - 4..top + 2], start, top - 4);
        }
    }

    fn draw(&self, g: &mut Grid, lights: bool, t: f64, floor: usize) {
        let Some((left, top)) = self.position(g) else { return };
        let pine = [0x185144, 0x21614e, 0x49746b];
        let bulbs = std::array::from_fn::<_, 4, _>(|i| {
            let phase = (t * 4.).floor() * 0.45 + i as f64 * 1.57;
            mix(0x173b38, BULBS[i], 0.59 + 0.22 * phase.sin())
        });
        for &(x, r, ch, tint) in &self.art {
            if top + r >= floor {
                break;
            }
            let col = left + (x - self.bounds.0);
            let c = &mut g[top + r][col];
            // The cuff and pom-pom already occupy these cells.
            if r < 2 && "▄█▟▙▐▌▀".contains(c.c) {
                continue;
            }
            let pixel = self.live && c.c == ch;
            let (glyph, color) = if lights && tint >= 3 { ('●', bulbs[tint as usize - 3]) } else { (ch, pine[tint as usize % 3]) };
            self.paint(c, col, top + r, glyph, color, pixel);
        }
    }

    fn hat(&self, rows: &mut [Vec<Cell>], start: usize, first: usize) {
        // Use half blocks for a curved crown and a hanging pom-pom.
        const HAT: [&str; 6] = [
            "          ▄█████▄▄",
            "       ▄███████████▄",
            "     ▄██████████▀ ▀██▄",
            "   ▄████████████▄   ▐█",
            "  ▄██████████████▄ ▟██▙",
            " ▐████████████████▌ ▀▀",
        ];
        for (y, (row, pattern)) in rows.iter_mut().zip(HAT).enumerate() {
            for (x, ch) in pattern.chars().enumerate() {
                let cell = &mut row[start + x];
                let crown = self.live && y >= 4 && ('⠁'..='⣿').contains(&cell.c);
                if ch == ' ' {
                    continue;
                }
                let color = match (y, x) {
                    (5, _) | (4, 19..) => 0x97afbb,
                    (0, _) | (1, 0..=11) | (2, 0..=9) | (3, 0..=7) | (4, 0..=5) => 0xbd404d,
                    (_, 13..=17) => 0x6c213a,
                    _ => 0x932b40,
                };
                self.paint(cell, start + x, first + y, ch, color, crown)
            }
        }
    }
}

pub struct Effects {
    scene: Scene,
    mark: Mark,
    codex: bool,
    snow: Snow,
    sprites: Sprites,
    last: f64,
    working: Option<f64>,
    message: (String, f64, f64),
}

impl Effects {
    pub fn new(c: &Config, p: &Options, agent: &str, update: Option<&str>) -> Self {
        Self {
            scene: Scene::default(),
            mark: Mark::default(),
            codex: agent == "codex",
            snow: Snow::default(),
            sprites: Sprites::new(c, p),
            last: 0.,
            working: None,
            message: (update.map(|s| format!("xmas {s} is out, run xmas --xmas-update")).unwrap_or_default(), 2., 10.),
        }
    }

    pub fn resize(&mut self) {
        self.snow = Snow::default();
        self.sprites.resize()
    }

    pub fn toast(&mut self, msg: &str, t: f64) {
        self.message = (msg.into(), t, t + 1.6)
    }

    pub fn hotkey(&mut self, key: &str, c: &mut Config, t: f64) {
        match key {
            "snow" | "lights" => {
                let on = if key == "snow" { &mut c.snow.enabled } else { &mut c.lights.enabled };
                *on = !*on;
                self.toast(&format!("{key} {}", if *on { "on" } else { "off" }), t)
            }
            "flyby" => {
                c.flyby.enabled = true;
                self.sprites.flight = t;
                self.toast("here they come", t)
            }
            "visit" => {
                c.visit.enabled = true;
                self.sprites.visit = t;
                self.toast("someone is at the door", t)
            }
            _ => (),
        }
    }

    pub fn scan(&mut self, g: &mut Grid, c: &Config) {
        self.scene = Scene::scan(g, c);
        if self.codex && c.codex.logo {
            self.mark.capture(g)
        }
    }

    pub fn draw(&mut self, g: &mut Grid, c: &Config, t: f64, top: usize, cursor: Option<(usize, usize)>) {
        let dt = (t - self.last).min(0.1);
        self.last = t;
        let scene = &self.scene;
        if scene.working {
            if self.working.is_none() {
                log("turn started")
            }
            self.working = Some(t)
        } else if self.working.is_some_and(|end| t - end > 0.4) {
            self.working = None;
            log("turn finished");
            if c.burst {
                self.snow.gust = 1.2
            }
            self.sprites.celebrate(t)
        }
        // Snow, drifts and sprites only paint blank cells. Give the hat
        // priority over all three while keeping it behind terminal output.
        if self.codex && c.codex.logo {
            self.mark.draw_hat(g, scene.floor);
            self.mark.draw(g, c.lights.enabled, t, scene.floor);
        }
        if c.lights.enabled {
            lights(g, scene, t, c.lights.spacing)
        }
        self.sprites.draw(g, scene.floor, c, t, dt);
        if c.snow.enabled {
            self.snow.draw(g, scene, &c.snow, t, dt, cursor)
        }
        if top == 1 {
            band(&mut g[0], t, &c.band.text)
        }
        let (msg, start, end) = &self.message;
        if c.toast && !msg.is_empty() && t >= *start && t < *end {
            let x = g[0].len().saturating_sub(msg.width() + 3);
            if top == 1 || g[0][x..].iter().all(|c| blank(c) || "·˙.*✶".contains(c.c)) {
                label(&mut g[0], x, &format!(" {msg} "), true)
            }
        }
    }
}

#[cfg(test)]
#[path = "visual_tests.rs"]
mod visual_tests;
