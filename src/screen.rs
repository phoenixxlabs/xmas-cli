//! Snapshot visible terminal cells and emit only changes since the last frame.

use alacritty_terminal::{
    Term,
    grid::Dimensions,
    index::{Column, Line},
    term::TermMode as Mode,
    vte::ansi::{CursorShape, NamedColor},
};
pub use alacritty_terminal::{
    term::cell::{Cell, Flags, Hyperlink},
    vte::ansi::{Color, Rgb},
};
use std::fmt::Write;
pub type Grid = Vec<Vec<Cell>>;
pub fn rgb(n: u32) -> Color {
    Color::Spec(Rgb { r: (n >> 16) as u8, g: (n >> 8) as u8, b: n as u8 })
}

pub fn blank(c: &Cell) -> bool {
    c.c == ' '
        && c.bg == Color::Named(NamedColor::Background)
        && !c.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::INVERSE | Flags::ALL_UNDERLINES | Flags::STRIKEOUT)
        && c.extra.is_none()
}

pub fn put(c: &mut Cell, ch: char, color: u32) {
    *c = Cell { c: ch, fg: rgb(color), ..Cell::default() }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Size {
    pub w: usize,
    pub h: usize,
    pub top: usize,
}

impl Dimensions for Size {
    fn columns(&self) -> usize {
        self.w
    }

    fn screen_lines(&self) -> usize {
        self.h - self.top
    }

    fn total_lines(&self) -> usize {
        self.screen_lines()
    }
}

impl Size {
    pub fn new((w, h): (u16, u16), band: bool) -> Self {
        Self { w: w.max(2) as usize, h: h.max(1) as usize, top: usize::from(w >= 30 && h >= 8 && band) }
    }

    pub fn pty(self) -> portable_pty::PtySize {
        portable_pty::PtySize { cols: self.w as u16, rows: self.screen_lines() as u16, pixel_width: 0, pixel_height: 0 }
    }

    pub fn snapshot<T>(self, term: &Term<T>, grid: &mut Grid) {
        grid.resize_with(self.h, Vec::new);
        for row in grid.iter_mut() {
            row.resize(self.w, Cell::default());
        }
        if self.top > 0 {
            grid[0].fill(Cell::default())
        }
        for (y, row) in grid[self.top..].iter_mut().enumerate() {
            let line = &term.grid()[Line(y as i32 - term.grid().display_offset() as i32)];
            for (x, c) in row.iter_mut().enumerate() {
                c.clone_from(&line[Column(x)])
            }
        }
    }
}

fn color(out: &mut String, c: Color, code: u8) {
    match c {
        Color::Spec(Rgb { r, g, b }) => write!(out, ";{code};2;{r};{g};{b}").unwrap(),
        Color::Indexed(n) => write!(out, ";{code};5;{n}").unwrap(),
        Color::Named(n) if (n as usize) < 16 => write!(out, ";{code};5;{}", n as u8).unwrap(),
        _ => (),
    }
}

fn style(out: &mut String, c: &Cell) {
    out.push_str("\x1b[0");
    for (f, s) in [
        (Flags::BOLD, ";1"),
        (Flags::DIM, ";2"),
        (Flags::ITALIC, ";3"),
        (Flags::ALL_UNDERLINES, ";4"),
        (Flags::INVERSE, ";7"),
        (Flags::HIDDEN, ";8"),
        (Flags::STRIKEOUT, ";9"),
    ] {
        if c.flags.intersects(f) {
            out.push_str(s)
        }
    }
    color(out, c.fg, 38);
    color(out, c.bg, 48);
    out.push('m')
}

/// The wheel moves through our own history. Also while that is empty: we are on the terminal's alternate
/// screen, where a wheel nobody asks for arrives as Up and Down and goes through the agent's prompts.
pub fn local_scroll<T>(term: &Term<T>) -> bool {
    !term.mode().intersects(Mode::ALT_SCREEN | Mode::MOUSE_MODE)
}

/// Claude asks for the mouse on its full screen, but ConPTY drops the request when it comes before raw input is
/// on. Ask for it here then, and pass the reports on. Codex scrolls by those arrow keys, so it keeps them.
fn lost_mouse<T>(term: &Term<T>, claude: bool) -> bool {
    claude && term.mode().contains(Mode::ALT_SCREEN) && !term.mode().intersects(Mode::MOUSE_MODE)
}

pub const MODES: &[(Mode, u16)] = &[
    (Mode::APP_CURSOR, 1),
    (Mode::MOUSE_REPORT_CLICK, 1000),
    (Mode::MOUSE_DRAG, 1002),
    (Mode::MOUSE_MOTION, 1003),
    (Mode::UTF8_MOUSE, 1005),
    (Mode::SGR_MOUSE, 1006),
    (Mode::BRACKETED_PASTE, 2004),
];
#[derive(Default)]
pub struct Renderer {
    pub previous: Grid,
    claude: bool,
    buffer: String,
    modes: Option<Mode>,
    cursor: Option<(usize, usize, u8)>,
}

impl Renderer {
    pub fn new(claude: bool) -> Self {
        Renderer { claude, ..Default::default() }
    }

    pub fn frame<T>(&mut self, grid: &mut Grid, term: &Term<T>, top: usize) -> &str {
        let s = &mut self.buffer;
        s.clear();
        if s.capacity() > 65536 {
            s.shrink_to(8192)
        }
        let mut mode = *term.mode();
        if local_scroll(term) || lost_mouse(term, self.claude) {
            mode.insert(Mode::MOUSE_REPORT_CLICK | Mode::SGR_MOUSE);
        }
        // Disable old tracking before switching to a mutually exclusive mouse mode.
        for enabled in [false, true] {
            for &(flag, n) in MODES {
                if mode.contains(flag) == enabled && self.modes.is_some_and(|m| m.contains(flag)) != mode.contains(flag) {
                    write!(s, "\x1b[?{n}{}", if mode.contains(flag) { 'h' } else { 'l' }).unwrap()
                }
            }
        }
        self.modes = Some(mode);
        let full = self.previous.is_empty();
        if full {
            s.push_str("\x1b[0m\x1b[2J")
        }
        let mut last = None;
        let mut link: Option<Hyperlink> = None;
        for (y, row) in grid.iter().enumerate() {
            let mut next = None;
            for (x, c) in row.iter().enumerate() {
                if c.flags.contains(Flags::WIDE_CHAR_SPACER) || if full { c == &Cell::default() } else { self.previous[y][x] == *c } {
                    continue;
                }
                if next != Some(x) {
                    write!(s, "\x1b[{};{}H", y + 1, x + 1).unwrap()
                }
                let attrs = (c.fg, c.bg, c.flags);
                if last != Some(attrs) {
                    style(s, c);
                    last = Some(attrs)
                }
                let uri = c.hyperlink();
                if uri != link {
                    write!(s, "\x1b]8;;{}\x1b\\", uri.as_ref().map_or("", |h| h.uri())).unwrap();
                    link = uri
                }
                s.push(if c.c.is_control() { ' ' } else { c.c });
                if let Some(z) = c.zerowidth() {
                    s.extend(z)
                }
                next = Some(x + 1 + usize::from(c.flags.contains(Flags::WIDE_CHAR)));
            }
        }
        if link.is_some() {
            s.push_str("\x1b]8;;\x1b\\")
        }
        let point = term.grid().cursor.point;
        let cs = term.cursor_style();
        let shape = match cs.shape {
            CursorShape::Beam => 5,
            CursorShape::Underline => 3,
            _ => 1,
        } + u8::from(!cs.blinking);
        let cursor = (mode.contains(Mode::SHOW_CURSOR) && term.grid().display_offset() == 0 && cs.shape != CursorShape::Hidden)
            .then_some((point.column.0 + 1, point.line.0 as usize + top + 1, shape));
        if !s.is_empty() || cursor != self.cursor {
            if let Some((x, y, q)) = cursor {
                write!(s, "\x1b[0m\x1b[{y};{x}H\x1b[{q} q\x1b[?25h").unwrap()
            } else {
                s.push_str("\x1b[?25l")
            }
            self.cursor = cursor;
        }
        std::mem::swap(&mut self.previous, grid);
        s
    }
}
