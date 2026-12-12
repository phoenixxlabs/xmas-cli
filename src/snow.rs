//! Advance three layers of snow and melt the drifts that collect on horizontal rules.

use crate::{config, effects::Scene, screen::*};
use std::collections::HashMap;
const SPEED: [f64; 3] = [0.55, 0.9, 1.3];
struct Flake {
    x: usize,
    y: f64,
    lean: f64,
    speed: f64,
    layer: usize,
}

impl Flake {
    fn new(w: usize, h: usize) -> Self {
        let roll = fastrand::f64();
        let layer = if roll < 0.58 {
            0
        } else if roll < 0.9 {
            1
        } else {
            2
        };
        Self {
            x: fastrand::usize(..w),
            y: if h == 0 { -fastrand::f64() * 3. } else { fastrand::f64() * h as f64 },
            lean: 0.,
            speed: (2.5 + fastrand::f64() * 0.9) * SPEED[layer],
            layer,
        }
    }
}

#[derive(Default)]
pub struct Snow {
    flakes: Vec<Flake>,
    drifts: HashMap<(usize, usize), (u8, f64)>,
    pub gust: f64,
}

impl Snow {
    pub fn draw(&mut self, g: &mut Grid, scene: &Scene, c: &config::Snow, t: f64, dt: f64, cursor: Option<(usize, usize)>) {
        let w = g[0].len();
        let h = g.len();
        let count = ((w * h) as f64 * c.density).round().clamp(6., 400.) as usize;
        self.flakes.resize_with(count, || Flake::new(w, h));
        self.gust *= (-dt / 1.4).exp();
        let breeze = c.wind * (0.5 + 0.25 * (t * 0.13).sin()) + self.gust * 2.4;
        let glyphs = ["far", "mid", "near"].map(|k| c.glyphs[k].chars().next().unwrap());
        for f in &mut self.flakes {
            let prev = f.y.floor();
            let speed = f.speed * (1. + self.gust * 0.25);
            f.y += speed * dt;
            if f.y >= h as f64 {
                *f = Flake::new(w, 0);
                continue;
            }
            let moved = f.y.floor() != prev;
            if moved {
                f.lean += breeze * SPEED[f.layer] / speed;
                f.x = (f.x as f64 + f.lean.trunc()).rem_euclid(w as f64) as usize % w;
                f.lean = f.lean.fract();
            }
            if f.y < 0. {
                continue;
            }
            let x = f.x;
            let y = f.y as usize;
            if y >= scene.floor || cursor == Some((x, y)) || !blank(&g[y][x]) {
                continue;
            }
            if c.drift && moved && scene.ledge(x, y + 1) {
                let key = (x, y + 1);
                if self.drifts.contains_key(&key) || self.drifts.keys().filter(|k| k.1 == y + 1).count() < (w / 5).max(3) {
                    let d = self.drifts.entry(key).or_default();
                    d.0 = (d.0 + 1).min(3);
                    d.1 = t + 8. + fastrand::f64() * 10.;
                }
                *f = Flake::new(w, 0);
                continue;
            }
            if !g[y][x.saturating_sub(c.clearance)..(x + 1 + c.clearance).min(w)].iter().all(blank) {
                continue;
            }
            let mut ch = glyphs[f.layer];
            if f.layer == 0 && ch == '·' {
                ch = ['˙', '·', '.'][(f.y.fract() * 3.) as usize]
            }
            put(&mut g[y][x], ch, [0x6b8aab, 0xb9d4ef, 0xffffff][f.layer])
        }
        self.drifts.retain(|&(x, y), (depth, melt)| {
            if !c.drift || y >= scene.floor || !scene.ledge(x, y) || !blank(&g[y - 1][x]) {
                return false;
            }
            if t >= *melt {
                *depth -= 1;
                *melt = t + 6. + fastrand::f64() * 8.;
                if *depth == 0 {
                    return false;
                }
            }
            let ch = if *depth > 1 {
                '▀'
            } else if x % 2 == 1 {
                '▘'
            } else {
                '▝'
            };
            put(&mut g[y][x], ch, [0, 0x9fb8d1, 0xdcebf8, 0xffffff][*depth as usize]);
            true
        });
    }
}
