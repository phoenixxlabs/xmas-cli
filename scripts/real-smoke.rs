mod support;
use alacritty_terminal::term::TermMode;
use anyhow::{Result, ensure};
use std::{
    io::Write,
    time::{Duration, Instant},
};
use support::{Session, wrapper};
fn main() -> Result<()> {
    let mut cmd = wrapper()?;
    cmd.arg("--claude");
    let mut session = Session::new(cmd, 120, 36)?;
    session.until(|s| s.contains('❯') || s.contains("Try \""))?;
    session.pump(1000)?;
    ensure!(!session.text().contains("trust this folder"), "Claude is waiting for a workspace trust decision");
    ensure!(
        session.screen.mode().contains(TermMode::ALT_SCREEN | TermMode::SGR_MOUSE),
        "missing alternate screen or mouse mode {:?}\n{}",
        session.screen.mode(),
        session.text()
    );
    session.writer.write_all(b"/he")?;
    session.until(|s| s.contains("/help"))?;
    session.writer.write_all(b"\x1b")?;
    session.pump(400)?;
    session.writer.write_all(b"\x15")?;
    session.pump(200)?;
    session.writer.write_all(b"/exit\r")?;
    let start = Instant::now();
    loop {
        session.pump(60)?;
        if let Some(status) = session.child.try_wait()? {
            ensure!(status.success(), "exit {status}");
            break;
        }
        ensure!(start.elapsed() < Duration::from_secs(20), "timeout")
    }
    session.pump(100)?;
    ensure!(!session.screen.mode().intersects(TermMode::ALT_SCREEN | TermMode::SGR_MOUSE), "terminal not restored");
    println!("Claude prompt, menu, exit and terminal restoration passed");
    Ok(())
}
