mod support;
use alacritty_terminal::{
    grid::Dimensions,
    index::{Column, Line},
    term::cell::Flags,
    vte::ansi::Color,
};
use anyhow::{Result, ensure};
use fontdue::Font;
use std::{env, fs, io::Write, path::Path};
use support::{Session, wrapper};
const CW: usize = 11;
const CH: usize = 22;
fn rgb(c: Color, default: [u8; 3]) -> [u8; 3] {
    let n = match c {
        Color::Spec(c) => return [c.r, c.g, c.b],
        Color::Named(c) if (c as usize) < 16 => c as u8,
        Color::Indexed(n) => n,
        _ => return default,
    };
    match n {
        0..16 => {
            let v: [u32; 16] = [
                0, 0xcd3131, 0x0dbc79, 0xe5e510, 0x2472c8, 0xbc3fbc, 0x11a8cd, 0xe5e5e5, 0x666666, 0xf14c4c, 0x23d18b, 0xf5f543, 0x3b8eea,
                0xd670d6, 0x29b8db, 0xffffff,
            ];
            let [_, r, g, b] = v[n as usize].to_be_bytes();
            [r, g, b]
        }
        16..232 => [36, 6, 1].map(|d| [0, 95, 135, 175, 215, 255][((n - 16) / d % 6) as usize]),
        _ => [8 + (n - 232) * 10; 3],
    }
}
fn paint(s: &Session, path: &str, fonts: &[Font]) -> Result<()> {
    let width = s.screen.columns() * CW;
    let height = s.screen.screen_lines() * CH;
    let mut image = vec![0u8; width * height * 3];
    for y in 0..s.screen.screen_lines() {
        for x in 0..s.screen.columns() {
            let c = &s.screen.grid()[Line(y as i32)][Column(x)];
            if c.flags.contains(Flags::WIDE_CHAR_SPACER) {
                continue;
            }
            let w = if c.flags.contains(Flags::WIDE_CHAR) { 2 * CW } else { CW };
            let mut fg = rgb(c.fg, [216, 230, 242]);
            let mut bg = rgb(c.bg, [11, 20, 32]);
            if c.flags.contains(Flags::INVERSE) {
                std::mem::swap(&mut fg, &mut bg)
            }
            for dy in 0..CH {
                let a = ((y * CH + dy) * width + x * CW) * 3;
                let color = if dy == CH - 3 && c.flags.intersects(Flags::ALL_UNDERLINES) { fg } else { bg };
                for px in image[a..a + w * 3].as_chunks_mut::<3>().0 {
                    px.copy_from_slice(&color)
                }
            }
            if c.c == ' ' || c.flags.contains(Flags::HIDDEN) {
                continue;
            }
            for ch in std::iter::once(c.c).chain(c.zerowidth().unwrap_or_default().iter().copied()) {
                let font = fonts.iter().find(|f| f.has_glyph(ch)).unwrap_or(&fonts[0]);
                let (m, pixels) = font.rasterize(ch, 18.);
                for (i, alpha) in pixels.into_iter().enumerate() {
                    let dy = 17 - m.ymin - m.height as i32 + (i / m.width) as i32;
                    let skew = if c.flags.contains(Flags::ITALIC) { (15 - dy) / 5 } else { 0 };
                    let dx = m.xmin + (i % m.width) as i32 + skew;
                    if dy < 0 || dy >= CH as i32 {
                        continue;
                    }
                    let a = alpha as f32 / 255. * if c.flags.contains(Flags::DIM) { 0.6 } else { 1. };
                    for offset in 0..=i32::from(c.flags.contains(Flags::BOLD)) {
                        let col = dx + offset;
                        if col < 0 || col >= w as i32 {
                            continue;
                        }
                        let pos = ((y * CH + dy as usize) * width + x * CW + col as usize) * 3;
                        for k in 0..3 {
                            image[pos + k] = (image[pos + k] as f32 * (1. - a) + fg[k] as f32 * a) as u8
                        }
                    }
                }
            }
        }
    }
    if let Some(dir) = Path::new(path).parent() {
        fs::create_dir_all(dir)?
    }
    let mut png = png::Encoder::new(fs::File::create(path)?, width as u32, height as u32);
    png.set_color(png::ColorType::Rgb);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()?.write_image_data(&image)?;
    println!("wrote {path} ({width}x{height})");
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let opt = |key: &str| args.windows(2).find(|p| p[0] == key).map(|p| p[1].as_str());
    let fonts: Vec<_> = [
        opt("--font").unwrap_or("C:/Windows/Fonts/CascadiaMono.ttf"),
        "C:/Windows/Fonts/seguisym.ttf",
        "C:/Windows/Fonts/msyh.ttc",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/System/Library/Fonts/Menlo.ttc",
    ]
    .iter()
    .filter_map(|p| Font::from_bytes(fs::read(p).ok()?, Default::default()).ok())
    .collect();
    ensure!(!fonts.is_empty(), "specify a monospace TTF with --font");
    let mut cmd = wrapper()?;
    cmd.args(opt("--args").unwrap_or("").split_whitespace());
    if let Some(dir) = opt("--cwd") {
        cmd.cwd(dir)
    }
    if let Some(bin) = opt("--bin") {
        cmd.env("XMAS_CLAUDE_BIN", std::path::absolute(bin)?)
    }
    let tmp = tempfile::tempdir()?;
    if !args.iter().any(|s| s == "--theme-home") {
        cmd.env("XMAS_HOME", tmp.path());
        cmd.env("CLAUDE_CONFIG_DIR", tmp.path().join("claude"))
    }
    let w = opt("--cols").unwrap_or("130").parse()?;
    let h = opt("--rows").unwrap_or("38").parse()?;
    ensure!((2..=1000).contains(&w) && (1..=500).contains(&h), "invalid size");
    let mut s = Session::new(cmd, w, h)?;
    let out = opt("--out").unwrap_or("shots/shot.png");
    let prefix = out.trim_end_matches(".png");
    s.pump(opt("--wait").unwrap_or("4000").parse()?)?;
    paint(&s, out, &fonts)?;
    if let Some(input) = opt("--type") {
        s.writer.write_all(input.as_bytes())?;
        s.pump(opt("--then").unwrap_or("1500").parse()?)?;
        paint(&s, opt("--out2").unwrap_or(&format!("{prefix}-2.png")), &fonts)?;
        if let Some(delay) = opt("--then2") {
            s.pump(delay.parse()?)?;
            paint(&s, opt("--out3").unwrap_or(&format!("{prefix}-3.png")), &fonts)?
        }
    }
    if args.iter().any(|s| s == "--dump") {
        println!("{}", s.text())
    }
    Ok(())
}
