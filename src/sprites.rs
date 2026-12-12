//! Draw the sleigh and walking visitor using two vertical pixels per terminal cell.

use crate::{
    cli::Options,
    config::Config,
    effects::{BULBS, mix},
    screen::*,
};
fn pixel(ch: u8) -> u32 {
    match ch {
        b'R' => 0xe8404f,
        b'r' => 0xa52a3a,
        b'W' => 0xf6f9ff,
        b'S' => 0xf3c9a5,
        b'K' => 0x23232e,
        b'Y' => 0xf2c14e,
        b'T' => 0xd9b98a,
        b'B' => 0xb07a4c,
        b'b' => 0x6e4a2e,
        b'N' => 0xff3b4d,
        b'O' => 0xff9f43,
        b'G' => 0x5fcf80,
        b'g' => 0x8fb8d8,
        b'U' => 0x4fa8e8,
        b'E' => 0x3fbf78,
        b'P' => 0xb46be0,
        _ => 0,
    }
}
// Each pair of pixel rows shares one terminal row.
fn paint(g: &mut [Vec<Cell>], x: i32, y: usize, art: &[&str], flip: bool) {
    for (r, pair) in art.as_chunks::<2>().0.iter().enumerate() {
        let Some(row) = g.get_mut(y + r) else { break };
        for (i, (a, b)) in pair[0].bytes().zip(pair[1].bytes()).enumerate() {
            let dx = if flip { pair[0].len() - 1 - i } else { i };
            let Some(c) = row.get_mut((x + dx as i32) as usize) else {
                continue;
            };
            if !blank(c) {
                continue;
            }
            match (pixel(a), pixel(b)) {
                (0, 0) => (),
                (a, 0) => put(c, '▀', a),
                (0, b) => put(c, '▄', b),
                (a, b) if a == b => put(c, '█', a),
                (a, b) => {
                    put(c, '▀', a);
                    c.bg = rgb(b)
                }
            }
        }
    }
}

const SLEIGH: [&str; 14] = [
    "............RRRR..........",
    "..........WRRRRRR.........",
    "...........RRRRRRR........",
    "....Y.Y....WWWWWWW........",
    "...EEYEE...WSSSKSS........",
    ".Y.EEYEE.Y.WSSSSSR........",
    "RRREEYEEUYUWWWWWWW...YYY..",
    "rYREEYEEUYURRWWWWRR..YRRY.",
    ".rYRRRRRRRRRRWWRRRRRRYRYYY",
    "..rYYYYYYYYYYYYYYYYYYR....",
    "...rRRRRRRYRYRRRRRRRr...YY",
    "....rrrrrrrrrrrrrrrr.....Y",
    "......Y..........Y......Y.",
    "..YYYYYYYYYYYYYYYYYYYYYY..",
];
const DEER: [&str; 14] = [
    "..........b..b.b...",
    "..........bb.bbb...",
    "...........bbb.....",
    ".........TT.BBB....",
    "...........BBKB....",
    "...........BBTTTBN.",
    "..T........RRYT....",
    "...BBBBBBBBYB......",
    "YYYBTBBTBBBY.......",
    "...bBBBBBbT........",
    "..bb.b..B.BB.......",
    ".bb.b....B..BB.....",
    "b..b......BB..b....",
    "..b.........b......",
];

#[test]
fn full_team_fits_the_sprite_bounds() {
    let width = SLEIGH[0].len() + 3 * DEER[0].len();
    for art in [&SLEIGH, &DEER] {
        assert!(art.iter().all(|row| row.len() == art[0].len()));
    }
    for t in [0., 0.2] {
        let mut frame = vec![vec![Cell::default(); width]; 7];
        team(&mut frame, 0, 0, 3, t);
        assert_eq!(frame[6][2].fg, rgb(pixel(b'Y')));
        assert_eq!(frame[2][width - 2].fg, rgb(pixel(b'N')));
    }
}

fn team(g: &mut [Vec<Cell>], x: i32, y: usize, n: usize, t: f64) {
    paint(g, x, y, &SLEIGH, false);
    for k in 0..n {
        let mut deer = DEER;
        if k + 1 != n {
            deer[5] = "...........BBTTTBb.";
            deer[8] = "YYYBTBBTBBBYYYYYYYY";
        }
        if ((t * 5.5) as usize + k) % 2 == 1 {
            deer[10..].copy_from_slice(&["....bb..BB.........", "...b.b...BB........", "..b...b..b.B.......", ".b.....bb...b......"]);
        }
        paint(g, x + (SLEIGH[0].len() + k * DEER[0].len()) as i32, y, &deer, false);
    }
    trail(g, x, y, t);
}

fn trail(g: &mut [Vec<Cell>], x: i32, y: usize, t: f64) {
    for d in 1..=16 {
        for (r, row) in g[y..y + 7].iter_mut().enumerate() {
            let h = (((x - d) as f64 * 12.9898 + (y + r) as f64 * 78.233 + (t * 9.).floor() * 3.7).sin() * 43758.5453).rem_euclid(1.);
            if h < 0.2 * (1. - d as f64 / 17.)
                && let Some(c) = row.get_mut((x - d) as usize)
                && blank(c)
            {
                put(c, ['·', '.', '*'][(h * 100.) as usize % 3], mix(0xbfe3ff, 0x2c4058, d as f64 / 17.))
            }
        }
    }
}

struct Visit {
    table: usize,
    y: usize,
    age: f64,
    gift: usize,
    kind: usize,
}

impl Visit {
    fn clear(g: &[Vec<Cell>], x: usize, y: usize) -> bool {
        y + 3 <= g.len() && g[y..y + 3].iter().all(|r| r[..x + 18].iter().all(blank))
    }

    fn start(g: &[Vec<Cell>], kind: usize) -> Option<Self> {
        let w = g[0].len();
        if w < 60 {
            return None;
        }
        let mut xs: Vec<_> = (14..=w - 18).step_by(3).collect();
        fastrand::shuffle(&mut xs);
        for y in (g.len().saturating_sub(13).max(1)..=g.len().saturating_sub(6)).rev() {
            if let Some(&table) = xs.iter().find(|&&x| Self::clear(g, x, y)) {
                return Some(Self { table, y, age: 0., kind, gift: fastrand::usize(..4) });
            }
        }
        None
    }

    fn draw(&self, g: &mut [Vec<Cell>]) -> bool {
        let t = self.age;
        let x = self.table as i32;
        let y = self.y;
        let arrive = (x - 1) as f64 / 12. + 0.8;
        let steps: usize = if self.kind == 2 { 2 } else { 3 };
        let done = arrive + steps as f64 * 1.2;
        let leave = done + 2.8;
        if t > leave + arrive + 2. || !Self::clear(g, self.table, y) {
            return false;
        }
        let left = steps.saturating_sub(((t - arrive) / 1.2) as usize);
        if t > 0.4 {
            let art = match self.kind {
                0 => [
                    [".........", "TK.......", "TK.TK....", "TK.TK.TK."][left],
                    [".........", "TT.......", "TT.TT....", "TT.TT.TT."][left],
                    "WWWWWWWWW",
                    ".WWWWWWW.",
                ],
                1 => [
                    "g...g",
                    if left >= 3 { "gWWWg" } else { "g...g" },
                    if left >= 2 { "gWWWg" } else { "g...g" },
                    if left >= 1 { ".WWW." } else { ".ggg." },
                ],
                2 => [".......", ".......", [".......", "GOOO...", "GOOOOOO"][left], [".......", ".O.....", ".OOOO.."][left]],
                _ => [
                    if left > 0 { ".W..W." } else { "......" },
                    if left >= 2 { "WbbbWW" } else { "W...WW" },
                    if left >= 1 { "WbbbW." } else { "W...W." },
                    ".WWW..",
                ],
            };
            paint(g, x, y, &art, false);
            if t >= done + 0.4 {
                let ribbon = ["RRYRR", "UUYUU", "EEYEE", "PPYPP"][self.gift];
                paint(g, x + art[0].len() as i32 + 1, y, &[".Y.Y.", ribbon, ribbon, ribbon], false);
                if t < leave {
                    let msg = ["Mmm, cookies!", "Ahh, milk!", "For Rudolph!", "Ahh, cocoa!"][self.kind];
                    for (c, ch) in g[y - 1][self.table - 8..].iter_mut().zip(msg.chars()) {
                        if blank(c) {
                            put(c, ch, 0xf6f9ff);
                            c.flags.insert(Flags::BOLD)
                        }
                    }
                }
            }
        }
        let eating = t >= arrive && t < done;
        let dx = if t >= leave { x - 7 - ((t - leave) * 12.).round() as i32 } else { (x - 7).min(-6 + ((t - 0.4) * 12.).round() as i32) };
        let legs = if (t < arrive || t >= leave) && (t * 6.) as usize % 2 == 1 { "..KK.." } else { ".K..K." };
        let face = if eating && (t * 5.) as usize % 2 == 1 { ".WSKW." } else { ".WSSW." };
        paint(g, dx, y, &["..RRW.", ".RRRR.", face, ".WWWW.", if eating { "RRRRRR" } else { ".RRRR." }, legs], t >= leave);
        true
    }
}

struct Gift {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    color: u32,
}

pub struct Sprites {
    pub flight: f64,
    pub visit: f64,
    fly: Option<(f64, usize)>,
    guest: Option<Visit>,
    last: usize,
    gifts: Vec<Gift>,
    drop: f64,
    ended: f64,
}

impl Sprites {
    pub fn new(c: &Config, p: &Options) -> Self {
        Self {
            flight: if p.sleigh { 1.5 } else { c.flyby.gap() },
            visit: if p.santa { 1.5 } else { c.visit.gap() },
            fly: None,
            guest: None,
            last: 4,
            gifts: vec![],
            drop: 0.,
            ended: 0.,
        }
    }

    pub fn resize(&mut self) {
        self.fly = None;
        self.guest = None;
        self.gifts.clear()
    }

    pub fn celebrate(&mut self, t: f64) {
        if t > self.ended + 60. && fastrand::f64() < 0.3 {
            self.flight = t
        }
    }

    pub fn draw(&mut self, g: &mut Grid, floor: usize, c: &Config, t: f64, dt: f64) {
        let g = &mut g[..floor];
        let w = g[0].len();
        let n = (w.saturating_sub(34) / 19).clamp(1, 3);
        let width = SLEIGH[0].len() + DEER[0].len() * n;
        if !c.flyby.enabled {
            self.fly = None;
            self.gifts.clear()
        } else if t >= self.flight || self.fly.is_some() {
            let free =
                |y: usize| y + 7 <= floor && g[y..y + 7].iter().flatten().filter(|c| !blank(c)).take(w * 7 / 25 + 1).count() <= w * 7 / 25;
            let y = self
                .fly
                .map(|f| f.1)
                .filter(|&y| free(y))
                .or_else(|| {
                    // Prefer clear sky with a row of breathing room above and below.
                    g.windows(9).position(|rows| rows.iter().flatten().all(blank)).map(|i| i + 1)
                })
                .or_else(|| (1..floor).find(|&y| free(y)));
            if let Some(y) = y.filter(|_| w >= 42) {
                let x = self.fly.map_or_else(
                    || {
                        self.drop = t + 1.;
                        -(width as f64)
                    },
                    |f| f.0 + dt * 13.,
                );
                if x > w as f64 + 2. {
                    self.fly = None;
                    self.ended = t;
                    self.flight = t + c.flyby.gap()
                } else {
                    self.fly = Some((x, y));
                    team(g, x.round() as i32, y, n, t);
                    if c.flyby.items && t >= self.drop && self.gifts.len() < 8 {
                        self.drop = t + 0.9 + fastrand::f64() * 1.2;
                        self.gifts.push(Gift {
                            x: x + 6. + fastrand::f64() * 8.,
                            y: (y + 7) as f64,
                            vx: -2.5 - fastrand::f64() * 2.,
                            vy: 3. + fastrand::f64() * 1.5,
                            color: BULBS[fastrand::usize(..4)],
                        })
                    }
                }
            } else {
                self.fly = None;
                self.flight = t + 20.
            }
        }
        self.gifts.retain_mut(|item| {
            item.x += item.vx * dt;
            item.y += item.vy * dt;
            let x = item.x.round() as usize;
            let y = item.y as usize;
            if item.x < 0. || x >= w || y >= floor || !blank(&g[y][x]) {
                return false;
            }
            put(&mut g[y][x], '▣', item.color);
            true
        });
        if !c.visit.enabled {
            self.guest = None;
            return;
        }
        if self.guest.is_none() && t >= self.visit {
            let kind = if self.last == 4 { fastrand::usize(..4) } else { (self.last + fastrand::usize(1..4)) % 4 };
            self.guest = Visit::start(g, kind);
            if self.guest.is_some() { self.last = kind } else { self.visit = t + 25. }
        }
        if let Some(v) = &mut self.guest {
            v.age += dt;
            if !v.draw(g) {
                self.guest = None;
                self.visit = t + c.visit.gap()
            }
        }
    }
}
