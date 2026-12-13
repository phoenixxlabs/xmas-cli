//! Exercise the compositor with synthetic screens and a simulated clock.

use super::*;
use crate::config::resolve;
use alacritty_terminal::{Term, event::VoidListener, vte::ansi::Processor};
use serde_json::json;
fn grid(w: usize, h: usize) -> Grid {
    vec![vec![Cell::default(); w]; h]
}

fn write(row: &mut [Cell], s: &str) {
    for (c, ch) in row.iter_mut().zip(s.chars()) {
        c.c = ch
    }
}

fn text(row: &[Cell]) -> String {
    row.iter().map(|c| c.c).collect()
}

fn setup() -> (Config, Effects) {
    let c = resolve(&json!({}), None);
    let fx = Effects::new(&c, &Options::default(), "claude", None);
    (c, fx)
}

#[test]
fn landmarks_and_prompt() {
    let (c, mut fx) = setup();
    let mut base = grid(90, 30);
    write(&mut base[1], " ▐▛███▛█   Claude Code");
    write(&mut base[2], "▝▜██████▀  Model");
    write(&mut base[4], "├───────────┼───────────┤");
    for y in [25, 27] {
        write(&mut base[y], &"─".repeat(90))
    }
    write(&mut base[26], "❯ test");
    fx.scan(&mut base, &c);
    assert_eq!(fx.scene.floor, 26);
    assert_eq!(fx.scene.rules, [(25, 0, 90), (27, 0, 90)]);
    assert!(text(&base[0]).contains("▗▄▄▄▖•"));
    assert_eq!(base[2][1].fg, rgb(0xd7263d));
    let mut landed = false;
    for i in 0..150 {
        let mut g = base.clone();
        fx.draw(&mut g, &c, i as f64 / 10., 0, Some((5, 10)));
        assert!(blank(&g[10][5]));
        assert_eq!(g[26], base[26]);
        assert_eq!(g[28..], base[28..]);
        assert!(text(&g[25]).contains('━'));
        landed |= text(&g[25]).contains(['▘', '▝', '▀']);
    }
    assert!(landed)
}

#[test]
fn table_dividers_stay_plain_while_prompt_lights_and_snow_animate() {
    fastrand::seed(42);
    let mut c = resolve(&json!({}), None);
    c.snow.density = 0.1;
    c.snow.clearance = 0;
    let mut fx = Effects::new(&c, &Options::default(), "codex", None);
    let mut base = grid(90, 38);
    write(&mut base[2], "   Area                                Status");
    for y in (3..24).step_by(2) {
        write(&mut base[y][3..], &format!("{}  {}", "─".repeat(34), "─".repeat(30)));
        write(&mut base[y + 1], "    Professional installer             ✅ Ready");
    }
    write(&mut base[25], &format!("├{}┼{}┤", "─".repeat(42), "─".repeat(45)));
    write(&mut base[26], &format!("{}  ───", "─".repeat(85)));
    write(&mut base[27], &format!("label {}", "─".repeat(84)));
    write(&mut base[28], &"─".repeat(60));
    for y in [31, 33] {
        write(&mut base[y][1..], &"─".repeat(88));
    }
    write(&mut base[32], "› Codex to do anything");
    fx.scan(&mut base, &c);
    assert_eq!(fx.scene.rules, [(31, 1, 89), (33, 1, 89)]);
    assert_eq!(fx.scene.floor, 32);
    let mut landed = false;
    let mut changed = false;
    let mut first = base.clone();
    fx.draw(&mut first, &c, 0., 0, None);
    for i in 1..=150 {
        let mut frame = base.clone();
        fx.draw(&mut frame, &c, i as f64 / 10., 0, None);
        for (row, original) in frame[2..29].iter().zip(&base[2..29]) {
            for (actual, cell) in row.iter().zip(original) {
                if !blank(cell) {
                    assert_eq!(actual, cell);
                }
            }
        }
        changed |= frame[33] != first[33];
        landed |= text(&frame[31]).contains(['▘', '▝', '▀']);
        assert_eq!(frame[32], base[32]);
    }
    assert!(changed && landed);
}

#[test]
fn codex_mark_only_on_blank_cells() {
    let mut g = grid(60, 20);
    for row in &mut g[5..11] {
        write(&mut row[20..], &"⠿".repeat(20))
    }
    let mut mark = Mark::default();
    mark.capture(&g);
    let mut next = grid(80, 20);
    next[5][31].c = 'a';
    mark.capture(&next);
    mark.draw(&mut next, false, 0., 20);
    assert_eq!(next[5][30].c, '⠿');
    assert_eq!(next[5][31].c, 'a');
    let mut tiny = grid(10, 6);
    mark.draw(&mut tiny, true, 0., 6);
    assert!(tiny.iter().flatten().all(blank));
    write(&mut next[16], "  › prompt");
    assert_eq!(Scene::scan(&mut next, &setup().0).floor, 16)
}

#[test]
fn codex_live_logo_and_background_share_the_same_position() {
    let mut mark = Mark::default();
    for (w, h) in [(211, 54), (130, 38)] {
        let mut startup = grid(w, h);
        let x = (w - 32) / 2 + 1;
        let y = (h - 16) / 2 + 1;
        for row in &mut startup[y..y + 16] {
            write(&mut row[x..], &"⣿".repeat(32));
        }
        startup[y - 1][x + 10].c = '⠉';
        startup[y + 16][x + 10].c = '⠤';
        mark.capture(&startup);
        mark.draw_hat(&mut startup, h - 4);
        mark.draw(&mut startup, true, 0., h - 4);
        assert_eq!(startup[y][x + 16].c, '█');
        assert!(startup[y + 1].iter().any(|c| c.c == '●'));
        assert!(startup[y + 17..].iter().flatten().all(blank));
        let mut cleared = grid(w, h);
        mark.capture(&cleared);
        mark.draw_hat(&mut cleared, h - 4);
        mark.draw(&mut cleared, true, 0., h - 4);
        assert!(startup == cleared);
    }
}

#[test]
fn codex_wreath_respects_lights_text_and_composer() {
    let mut base = grid(80, 24);
    for row in &mut base[8..16] {
        write(&mut row[24..], &"⣿".repeat(32));
    }
    let mut mark = Mark::default();
    mark.capture(&base);
    let mut lit = grid(80, 24);
    lit[9][25].c = 'a';
    mark.capture(&lit);
    mark.draw_hat(&mut lit, 14);
    mark.draw(&mut lit, true, 0., 14);
    assert!(text(&lit[9]).contains('▐'));
    assert_eq!(lit[9][40].c, '█');
    assert_eq!(lit[9][25].c, 'a');
    assert!(lit[14..].iter().flatten().all(blank));
    let mut later = grid(80, 24);
    mark.draw_hat(&mut later, 14);
    mark.draw(&mut later, true, 1., 14);
    assert!(lit.iter().flatten().zip(later.iter().flatten()).any(|(a, b)| a.c == '●' && a.fg != b.fg));
    let mut unlit = grid(80, 24);
    write(&mut unlit[5][42..], "Chat");
    write(&mut unlit[10][24..], "one two");
    mark.capture(&unlit);
    mark.draw_hat(&mut unlit, 24);
    mark.draw(&mut unlit, false, 1., 24);
    assert_eq!(unlit[7][40].c, '█');
    assert_eq!(text(&unlit[5][42..46]), "Chat");
    assert_eq!(unlit[5][41].fg, rgb(0xbd404d));
    assert_eq!(unlit[5][42].bg, rgb(mix(0x080b10, 0xbd404d, 0.32)));
    assert_eq!(text(&unlit[10][24..31]), "one two");
    assert_ne!(unlit[10][27].bg, Cell::default().bg);
    assert_eq!(unlit[10][31].c, '⣿');
    assert_eq!(unlit[8][40].c, '█');
    assert!(unlit.iter().flatten().all(|c| c.c != '●'));
}

#[test]
fn partial_output_preserves_hat_and_wreath_until_text_clears() {
    let mut startup = grid(80, 24);
    for row in &mut startup[8..16] {
        write(&mut row[24..], &"⣿".repeat(32));
    }
    let mut mark = Mark::default();
    let mut render = |mut g: Grid| {
        mark.capture(&g);
        mark.draw_hat(&mut g, 22);
        mark.draw(&mut g, true, 0., 22);
        g
    };
    let expected = render(startup.clone());
    for row in &mut startup[4..16] {
        write(&mut row[40..], "Result");
        row[40].fg = rgb(0xaaddff);
        row[40].flags = Flags::BOLD;
        row[41].bg = rgb(0x334455);
    }
    for mut frame in [startup.clone(), grid(80, 24)] {
        for y in 4..16 {
            frame[y][40..46].clone_from_slice(&startup[y][40..46]);
        }
        let actual = render(frame);
        for y in 4..16 {
            assert_eq!(actual[y][..40], expected[y][..40]);
            assert_eq!(actual[y][46..], expected[y][46..]);
            assert_eq!(text(&actual[y][40..46]), "Result");
            assert_eq!(actual[y][40].fg, rgb(0xaaddff));
            assert_eq!(actual[y][40].flags, Flags::BOLD);
            assert_eq!(actual[y][41], startup[y][41]);
        }
        assert_ne!(actual[6][40].bg, Cell::default().bg);
        assert_ne!(actual[12][40].bg, Cell::default().bg);
    }
    assert_eq!(render(grid(80, 24)), expected);
}

#[test]
fn snow_never_changes_hat_pixels() {
    let mut c = resolve(&json!({}), None);
    let mut fx = Effects::new(&c, &Options::default(), "codex", None);
    let mut startup = grid(80, 24);
    for row in &mut startup[8..16] {
        write(&mut row[24..], &"⣿".repeat(32));
    }
    fx.scan(&mut startup, &c);
    let mut base = grid(80, 24);
    fx.scan(&mut base, &c);
    let mut expected = base.clone();
    fx.mark.draw_hat(&mut expected, 24);
    assert_eq!(expected[9][40].c, '█');
    c.snow.enabled = true;
    c.snow.clearance = 0;
    c.snow.density = 1.;
    for i in 0..60 {
        let mut frame = base.clone();
        fx.draw(&mut frame, &c, i as f64 / 20., 0, None);
        for (hat, actual) in expected.iter().flatten().zip(frame.iter().flatten()) {
            if !blank(hat) {
                assert_eq!(actual, hat);
            }
        }
    }
    write(&mut base[6][40..], "Output");
    fx.scan(&mut base, &c);
    fx.draw(&mut base, &c, 3., 0, None);
    assert!(text(&base[6]).contains("Output"));
}

#[test]
fn words_and_turns() {
    let (c, mut fx) = setup();
    let mut g = grid(80, 10);
    write(&mut g[2], "✻ Baked for 1m 2s · done 10:37");
    write(&mut g[3], "✻ Thinking… (esc to interrupt)");
    write(&mut g[4], "* lower for 4s");
    fx.scan(&mut g, &c);
    assert!(!text(&g[2]).contains("Baked"));
    assert!(text(&g[2]).contains(" for 1m 2s · done 10:37"));
    assert!(text(&g[4]).contains("lower"));
    assert!(fx.scene.working);
    fx.draw(&mut g, &c, 1., 0, None);
    let mut g = grid(80, 10);
    fx.scan(&mut g, &c);
    fx.draw(&mut g, &c, 1.5, 0, None);
    assert!(fx.snow.gust > 0.);
}

#[test]
fn sprites_and_gifts() {
    fastrand::seed(42);
    let p = Options::parse(["--sleigh", "--santa", "--no-snow"].map(String::from).into_iter());
    let c = p.config(&json!({}), None);
    let mut fx = Effects::new(&c, &p, "claude", None);
    let mut base = grid(100, 35);
    write(&mut base[1], "keep");
    write(&mut base[32], "› ");
    fx.scan(&mut base, &c);
    let mut deer = false;
    let mut gift = false;
    let mut speaks = false;
    for i in 0..240 {
        let mut g = base.clone();
        fx.draw(&mut g, &c, i as f64 / 10., 0, None);
        assert_eq!(&g[1][..4], &base[1][..4]);
        assert_eq!(&g[32..], &base[32..]);
        deer |= g.iter().flatten().any(|c| c.fg == rgb(0xff3b4d) || c.bg == rgb(0xff3b4d));
        gift |= g.iter().flatten().any(|c| c.c == '▣');
        speaks |= g.iter().flatten().any(|c| c.c == '!');
        if i == 239 {
            assert_eq!(g, base)
        }
    }
    assert!(deer && gift && speaks);
}

#[test]
fn countdown_rollover() {
    let day = |d| countdown(NaiveDate::from_ymd_opt(2026, 12, d).unwrap());
    assert_eq!(day(24), "Christmas is tomorrow");
    assert_eq!(day(25), "Merry Christmas");
    assert_eq!(day(26), "364 days to Christmas");
}

#[test]
fn wide_cells_styles_links_and_diffs() {
    let size = Size::new((50, 10), true);
    let mut term = Term::new(Default::default(), &size, VoidListener);
    let mut parser: Processor = Processor::new();
    for b in "\x1b[1;38;2;22;33;44m界a\u{301}\x1b]8;;https://example.org\x07link\x1b]8;;\x07".as_bytes() {
        parser.advance(&mut term, &[*b])
    }
    let mut renderer = Renderer::default();
    let mut g = vec![];
    size.snapshot(&term, &mut g);
    let out = renderer.frame(&mut g, &term, size.top);
    assert!(out.contains("界a\u{301}") || out.contains("a\u{301}"));
    assert!(out.contains("38;2;22;33;44"));
    assert!(out.contains("\x1b]8;;https://example.org\x1b\\link\x1b]8;;\x1b\\"));
    size.snapshot(&term, &mut g);
    assert!(renderer.frame(&mut g, &term, size.top).is_empty());
    parser.advance(&mut term, b"\x1b[2J");
    size.snapshot(&term, &mut g);
    assert!(!renderer.frame(&mut g, &term, size.top).is_empty())
}

#[test]
fn small_sizes() {
    let (c, mut fx) = setup();
    for (w, h) in [(2, 1), (10, 4), (28, 8), (61, 8), (120, 40)] {
        let mut base = grid(w, h);
        fx.resize();
        fx.scan(&mut base, &c);
        fx.draw(&mut base, &c, 1000., 0, None)
    }
}
