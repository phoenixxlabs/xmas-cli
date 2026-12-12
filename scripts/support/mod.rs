use alacritty_terminal::{
    Term,
    event::{Event, EventListener},
    grid::Dimensions,
    index::{Column, Line},
    term::{cell::Flags, test::TermSize},
    vte::ansi::Processor,
};
use anyhow::{Result, bail};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::{
    env,
    io::{Read, Write},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};

pub struct Proxy(mpsc::Sender<Event>);
impl EventListener for Proxy {
    fn send_event(&self, event: Event) {
        let _ = self.0.send(event);
    }
}
pub struct Session {
    pub screen: Term<Proxy>,
    pub child: Box<dyn Child + Send + Sync>,
    #[allow(dead_code)] // Keep the PTY open while reading frames.
    pub master: Box<dyn MasterPty + Send>,
    pub writer: Box<dyn Write + Send>,
    reader: Receiver<Vec<u8>>,
    events: Receiver<Event>,
    parser: Processor,
}
pub fn wrapper() -> Result<CommandBuilder> {
    // Cargo supplies the binary location to integration tests. Standalone
    // examples use the executable in the corresponding profile directory.
    let path = match option_env!("CARGO_BIN_EXE_xmas") {
        Some(path) => std::path::PathBuf::from(path),
        None => env::current_exe()?.parent().unwrap().parent().unwrap().join(format!("xmas{}", env::consts::EXE_SUFFIX)),
    };
    if !path.is_file() {
        bail!("build xmas with cargo build first")
    }
    let mut cmd = CommandBuilder::new(path);
    for (k, _) in env::vars_os() {
        if k.to_string_lossy().starts_with("CLAUDE_CODE_") {
            cmd.env_remove(k)
        }
    }
    cmd.env("XMAS_NO_UPDATE_CHECK", "1");
    cmd.arg("--safe");
    cmd.cwd(env::current_dir()?);
    Ok(cmd)
}
pub fn size(cols: u16, rows: u16) -> PtySize {
    PtySize { cols, rows, pixel_width: 0, pixel_height: 0 }
}
impl Session {
    pub fn new(cmd: CommandBuilder, cols: u16, rows: u16) -> Result<Self> {
        let pty = native_pty_system().openpty(size(cols, rows))?;
        let mut input = pty.master.try_clone_reader()?;
        let writer = pty.master.take_writer()?;
        let child = pty.slave.spawn_command(cmd)?;
        drop(pty.slave);
        let (tx, reader) = mpsc::sync_channel(16);
        thread::spawn(move || {
            let mut buf = [0; 8192];
            while let Ok(n) = input.read(&mut buf) {
                if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        let (send, events) = mpsc::channel();
        let screen = Term::new(Default::default(), &TermSize::new(cols.into(), rows.into()), Proxy(send));
        Ok(Self { child, screen, master: pty.master, writer, reader, events, parser: Processor::new() })
    }
    pub fn pump(&mut self, ms: u64) -> Result<()> {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            let Ok(b) = self.reader.recv_timeout(end.saturating_duration_since(Instant::now())) else {
                break;
            };
            self.parser.advance(&mut self.screen, &b);
            for event in self.events.try_iter() {
                if let Event::PtyWrite(s) = event {
                    self.writer.write_all(s.as_bytes())?
                }
            }
        }
        Ok(())
    }
    pub fn text(&self) -> String {
        let mut out = String::new();
        for y in 0..self.screen.screen_lines() {
            for x in 0..self.screen.columns() {
                let c = &self.screen.grid()[Line(y as i32)][Column(x)];
                if !c.flags.contains(Flags::WIDE_CHAR_SPACER) {
                    out.push(c.c)
                }
            }
            out.push('\n')
        }
        out
    }
    #[allow(dead_code)] // Timed screenshots use pump directly.
    pub fn until(&mut self, predicate: impl Fn(&str) -> bool) -> Result<()> {
        let end = Instant::now() + Duration::from_secs(15);
        while Instant::now() < end {
            self.pump(40)?;
            if predicate(&self.text()) {
                return Ok(());
            }
            if self.child.try_wait()?.is_some() {
                break;
            }
        }
        bail!("unexpected terminal contents\n{}", self.text())
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
