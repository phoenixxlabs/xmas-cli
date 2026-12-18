//! Drive the child PTY and the outer console on a single rendering thread.

use crate::{
    cli::{self, Options},
    config::{self, Config, log},
    effects::Effects,
    input::Router,
    links,
    screen::{MODES, Renderer, Rgb, Size},
};
use alacritty_terminal::{
    Term,
    event::{Event, EventListener, WindowSize},
    term::TermMode,
    vte::{
        self,
        ansi::{NamedColor, Processor},
    },
};
use anyhow::{Result, ensure};
use portable_pty::{CommandBuilder, native_pty_system};
use std::{
    env,
    io::{self, Read, Write},
    path::Path,
    sync::mpsc::{self, SyncSender},
    thread,
    time::{Duration, Instant},
};

struct Console {
    #[cfg(windows)]
    modes: Vec<(u32, u32)>,
}

impl Console {
    fn enter() -> Result<Self> {
        let guard = Self {
            #[cfg(windows)]
            modes: console_modes()?,
        };
        #[cfg(not(windows))]
        crossterm::terminal::enable_raw_mode()?;
        print!("\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[?1004h\x1b[0m\x1b[2J\x1b[H");
        io::stdout().flush()?;
        Ok(guard)
    }
}

#[cfg(windows)]
fn console_modes() -> Result<Vec<(u32, u32)>> {
    use windows_sys::Win32::System::Console::*;
    let mut saved = vec![];
    for id in [STD_OUTPUT_HANDLE, STD_INPUT_HANDLE] {
        let mut mode = 0;
        // The standard handles are borrowed for the lifetime of the process.
        unsafe {
            let h = GetStdHandle(id);
            ensure!(GetConsoleMode(h, &mut mode) != 0, "{}", io::Error::last_os_error());
            saved.push((id, mode));
        }
    }
    for &(id, mode) in &saved {
        let new = if id == STD_INPUT_HANDLE {
            (mode | ENABLE_VIRTUAL_TERMINAL_INPUT | ENABLE_EXTENDED_FLAGS)
                & !(ENABLE_ECHO_INPUT
                    | ENABLE_LINE_INPUT
                    | ENABLE_PROCESSED_INPUT
                    | ENABLE_QUICK_EDIT_MODE
                    | ENABLE_MOUSE_INPUT
                    | ENABLE_WINDOW_INPUT)
        } else {
            mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING | ENABLE_PROCESSED_OUTPUT
        };
        if unsafe { SetConsoleMode(GetStdHandle(id), new) } == 0 {
            let err = io::Error::last_os_error();
            restore(&saved);
            return Err(err.into());
        }
    }
    Ok(saved)
}

#[cfg(windows)]
fn restore(saved: &[(u32, u32)]) {
    use windows_sys::Win32::System::Console::*;
    for &(id, m) in saved {
        unsafe {
            SetConsoleMode(GetStdHandle(id), m);
        }
    }
}

impl Drop for Console {
    fn drop(&mut self) {
        let mut out = io::stdout().lock();
        for (_, n) in MODES {
            let _ = write!(out, "\x1b[?{n}l");
        }
        let _ = out.write_all(b"\x1b[?1004l\x1b[?7h\x1b[0m\x1b[0 q\x1b[?25h\x1b[?1049l");
        let _ = out.flush();
        #[cfg(windows)]
        restore(&self.modes);
        #[cfg(not(windows))]
        let _ = crossterm::terminal::disable_raw_mode();
    }
}

struct Events(mpsc::Sender<Event>);
impl EventListener for Events {
    fn send_event(&self, e: Event) {
        let _ = self.0.send(e);
    }
}

struct Passthrough(Vec<u8>);
impl vte::Perform for Passthrough {
    fn osc_dispatch(&mut self, p: &[&[u8]], _: bool) {
        if matches!(p.first(), Some(&b"7" | &b"9" | &b"99" | &b"777" | &b"52" | &b"1")) {
            self.0.extend(b"\x1b]");
            self.0.extend(p.join(&b';'));
            self.0.extend(b"\x1b\\");
        }
    }
}

enum Message {
    Input(Vec<u8>),
    Output(Vec<u8>),
    Stop,
}

fn pump(mut r: impl Read + Send + 'static, tx: SyncSender<Message>, input: bool) {
    thread::spawn(move || {
        let mut buf = [0; 16384];
        loop {
            match r.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    let b = buf[..n].to_vec();
                    if tx.send(if input { Message::Input(b) } else { Message::Output(b) }).is_err() {
                        return;
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        if input {
            let _ = tx.send(Message::Stop);
        }
    });
}

fn layout(c: &Config, plain: bool) -> Size {
    Size::new(crossterm::terminal::size().unwrap_or((80, 24)), !plain && c.band.enabled)
}

fn launch(bin: &Path, args: &[String]) -> Result<CommandBuilder> {
    let mut cmd = cli::command(bin);
    if cfg!(windows) && matches!(bin.extension().and_then(|s| s.to_str()), Some("bat" | "cmd")) {
        ensure!(
            !args.iter().any(|s| s.contains(['&', '|', '<', '>', '^', '%', '!', '"', '\r', '\n'])),
            "use a native executable or JS entry point for arguments with shell metacharacters"
        );
        cmd = std::process::Command::new("cmd.exe");
        cmd.args(["/d", "/c"]).arg(bin);
    }
    let mut b = CommandBuilder::new(cmd.get_program());
    b.args(cmd.get_args());
    b.args(args);
    b.cwd(env::current_dir()?);
    b.env("TERM", "xterm-256color");
    b.env("COLORTERM", "truecolor");
    b.env("XMAS", "1");
    Ok(b)
}

pub fn run(bin: &Path, args: &[String], p: &Options, mut c: Config, agent: &str, update: Option<&str>) -> Result<i32> {
    let mut plain = p.plain || env::var_os("XMAS_FAULT_INJECT").is_some();
    let mut size = layout(&c, plain);
    let pair = native_pty_system().openpty(size.pty())?;
    let mut writer = pair.master.take_writer()?;
    let (tx, rx) = mpsc::sync_channel(8);
    pump(pair.master.try_clone_reader()?, tx.clone(), false);
    let _console = Console::enter()?;
    let mut child = pair.slave.spawn_command(launch(bin, args)?)?;
    drop(pair.slave);
    log(format!("spawned {:?} {}", child.process_id(), bin.display()));
    let signal = tx.clone();
    ctrlc::set_handler(move || {
        let _ = signal.send(Message::Stop);
    })?;
    pump(io::stdin(), tx, true);
    let (send, events) = mpsc::channel();
    let mut term = Term::new(alacritty_terminal::term::Config { scrolling_history: 2000, ..Default::default() }, &size, Events(send));
    let mut parser: Processor = Processor::new();
    let mut osc = vte::Parser::new();
    let mut pass = Passthrough(vec![]);
    let mut router = Router::default();
    let mut renderer = Renderer::new(agent == "claude");
    let mut fx = Effects::new(&c, p, agent, update);
    let start = Instant::now();
    let mut next = start;
    let mut poll = start;
    let mut check = start;
    let mut preset = None;
    let stamp = || std::fs::metadata(config::path()).and_then(|m| m.modified()).ok();
    let mut modified = stamp();
    let mut grid = vec![];
    let mut base = vec![];
    let mut dirty = true;
    let mut output = io::stdout().lock();
    let mut frames = 0;
    let mut bytes = 0;
    let mut perf = start;
    loop {
        let now = Instant::now();
        let t = start.elapsed().as_secs_f64();
        if now >= poll {
            if let Some(status) = child.try_wait()? {
                log(format!("exit {}", status.exit_code()));
                return Ok(status.exit_code() as i32);
            }
            poll = now + Duration::from_millis(30);
            if now >= check {
                check = now + Duration::from_millis(200);
                let new = stamp();
                if new != modified
                    && let Ok(file) = config::read()
                {
                    modified = new;
                    c = p.config(&file, preset);
                    log("config reloaded");
                    dirty = true;
                }
            }
            let new = layout(&c, plain);
            if new != size {
                size = new;
                term.resize(size);
                pair.master.resize(size.pty())?;
                renderer.previous.clear();
                fx.resize();
                dirty = true;
            }
        }
        if parser.sync_timeout().sync_timeout().is_some_and(|deadline| now >= deadline) {
            parser.stop_sync(&mut term);
            dirty = true;
        }
        let pending = router.timeout();
        if !pending.is_empty() {
            let _ = writer.write_all(&pending);
        }
        if now >= next {
            next = now + Duration::from_secs_f64(1. / c.fps as f64);
            if dirty || !plain {
                if dirty {
                    size.snapshot(&term, &mut base);
                    links::scan(&mut base);
                    if !plain {
                        fx.scan(&mut base, &c);
                    }
                    dirty = false;
                }
                grid.clone_from(&base);
                let point = term.grid().cursor.point;
                let cursor = (term.mode().contains(TermMode::SHOW_CURSOR) && term.grid().display_offset() == 0)
                    .then_some((point.column.0, point.line.0 as usize + size.top));
                if !plain && std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fx.draw(&mut grid, &c, t, size.top, cursor))).is_err()
                {
                    log("effects failed, using plain mirror");
                    plain = true;
                    dirty = true;
                    poll = now;
                    continue;
                }
                if let Some((x, y)) = cursor
                    && y >= size.top
                    && x < size.w
                    && crate::screen::blank(&base[y][x])
                {
                    grid[y][x].clone_from(&base[y][x]);
                }
                let frame = renderer.frame(&mut grid, &term, size.top);
                if !frame.is_empty() {
                    output.write_all(frame.as_bytes())?;
                    output.flush()?;
                }
                frames += 1;
                bytes += frame.len();
                if perf.elapsed().as_secs() >= 10 {
                    log(format!("perf: {frames} frames, {bytes} bytes"));
                    frames = 0;
                    bytes = 0;
                    perf = now
                }
            }
        }
        match rx.recv_timeout(next.min(poll).saturating_duration_since(Instant::now()).min(Duration::from_millis(15))) {
            Ok(Message::Stop) => {
                let _ = child.kill();
                return Ok(143);
            }
            Ok(Message::Input(data)) => {
                let (b, actions) = router.feed(
                    &data,
                    &c,
                    &renderer.previous,
                    size.top,
                    term.mode().contains(TermMode::FOCUS_IN_OUT),
                    crate::screen::local_scroll(&term),
                );
                use alacritty_terminal::grid::Scroll;
                if router.scroll_delta != 0 {
                    term.scroll_display(Scroll::Delta(router.scroll_delta));
                    dirty = true;
                    next = now;
                } else if term.grid().display_offset() > 0 && !matches!(b.as_slice(), b"" | b"\x1b[I" | b"\x1b[O") {
                    term.scroll_display(Scroll::Bottom);
                    dirty = true;
                    next = now;
                }
                let _ = writer.write_all(&b);
                for action in actions {
                    if action == "preset" {
                        let name = match c.preset.as_str() {
                            "calm" => "festive",
                            "festive" => "max",
                            _ => "calm",
                        };
                        dirty = true;
                        preset = Some(name);
                        c = p.config(&config::read().unwrap_or_default(), preset);
                        poll = now;
                        fx.toast(name, t)
                    } else {
                        fx.hotkey(&action, &mut c, t)
                    }
                }
            }
            Ok(Message::Output(data)) => {
                // Interactive output should remain responsive at low animation rates.
                next = next.min(now + Duration::from_millis(8));
                parser.advance(&mut term, &data);
                if term.grid().display_offset() > 0 && term.mode().intersects(TermMode::MOUSE_MODE | TermMode::ALT_SCREEN) {
                    term.scroll_display(alacritty_terminal::grid::Scroll::Bottom);
                }
                dirty = true;
                osc.advance(&mut pass, &data);
                for e in events.try_iter() {
                    match e {
                        Event::PtyWrite(s) => {
                            let _ = writer.write_all(s.as_bytes());
                        }
                        Event::ColorRequest(n, f) => {
                            let rgb = if n == NamedColor::Background as usize {
                                Rgb { r: 11, g: 20, b: 32 }
                            } else {
                                Rgb { r: 234, g: 246, b: 255 }
                            };
                            let _ = writer.write_all(f(rgb).as_bytes());
                        }
                        Event::TextAreaSizeRequest(f) => {
                            let _ = writer.write_all(
                                f(WindowSize { num_cols: size.w as u16, num_lines: size.pty().rows, cell_width: 8, cell_height: 16 })
                                    .as_bytes(),
                            );
                        }
                        Event::Title(s) => write!(pass.0, "\x1b]0;{}{}\x07", c.title_prefix, s)?,
                        Event::Bell => pass.0.push(7),
                        _ => (),
                    }
                }
                if !pass.0.is_empty() {
                    output.write_all(&pass.0)?;
                    output.flush()?;
                    pass.0.clear()
                }
            }
            Err(_) => (),
        }
    }
}
