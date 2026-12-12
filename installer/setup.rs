//! Per-user Windows setup. The release build embeds the same ZIP offered to portable users.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("xmas Setup requires Windows x64.");
}

#[cfg(windows)]
fn main() {
    if let Err(error) = windows::run() {
        if std::env::args_os().nth(1).is_none_or(|arg| arg != "--verify") {
            windows::failure(&format!("{error:#}"));
        }
        std::process::exit(1);
    }
}

#[cfg(windows)]
mod windows {
    use anyhow::{Context, Result, ensure};
    use std::{
        env, fs,
        io::{self, Cursor},
        path::{Path, PathBuf},
        ptr,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    use winreg::{
        RegKey,
        enums::*,
        types::{FromRegValue, ToRegValue},
    };
    use zip::ZipArchive;

    const VERSION: &str = env!("CARGO_PKG_VERSION");
    const ENTRY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\PhoenixxLabs.xmas";
    const SETUP: &str = "xmas-setup.exe";
    #[cfg(xmas_bundle)]
    const PACKAGE: &[u8] =
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/target/packages/xmas-cli-v", env!("CARGO_PKG_VERSION"), "-windows-x64.zip"));
    #[cfg(not(xmas_bundle))]
    const PACKAGE: &[u8] = &[];

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    fn message(text: &str, style: u32) -> i32 {
        let title = wide(&format!("xmas Setup {VERSION}  ·  PhoenixxLabs"));
        let text = wide(text);
        // Both buffers are NUL terminated and live until the modal call returns.
        unsafe { MessageBoxW(ptr::null_mut(), text.as_ptr(), title.as_ptr(), style | MB_SETFOREGROUND) }
    }

    pub fn failure(reason: &str) {
        message(reason, MB_ICONERROR);
    }

    fn edit_path(current: &str, dir: &str, add: bool) -> String {
        let matches = |s: &str| s.trim().trim_matches('"').trim_end_matches('\\').eq_ignore_ascii_case(dir);
        if add {
            if current.split(';').any(matches) {
                return current.to_owned();
            }
            if current.is_empty() {
                return dir.into();
            }
            format!("{dir};{current}")
        } else {
            current.split(';').filter(|p| !matches(p)).collect::<Vec<_>>().join(";")
        }
    }

    fn user_path(key: &RegKey, dir: &str, add: bool) -> Result<bool> {
        let (current, kind) = match key.get_raw_value("Path") {
            Ok(raw) => {
                ensure!(matches!(raw.vtype, REG_SZ | REG_EXPAND_SZ), "Unsupported user PATH type");
                (String::from_reg_value(&raw)?, raw.vtype)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => (String::new(), REG_EXPAND_SZ),
            Err(e) => return Err(e.into()),
        };
        let new = edit_path(&current, dir, add);
        if new == current {
            return Ok(false);
        }
        let mut value = new.to_reg_value();
        value.vtype = kind;
        key.set_raw_value("Path", &value)?;
        Ok(true)
    }

    fn notify() {
        let name = wide("Environment");
        // Notify Explorer so new terminals inherit the updated user environment.
        unsafe {
            SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, name.as_ptr() as isize, SMTO_ABORTIFHUNG, 1000, ptr::null_mut());
        }
    }

    fn unpack(dir: &Path) -> Result<()> {
        let mut bundle = ZipArchive::new(Cursor::new(PACKAGE)).context("Build Setup with the release package")?;
        bundle.extract(dir)?;
        for name in ["xmas.exe", "LICENSE", "COMMERCIAL-LICENSE.md", "THIRD-PARTY.txt"] {
            ensure!(dir.join(name).is_file(), "Missing {name}");
        }
        ensure!(fs::read_to_string(dir.join("LICENSE"))?.contains("PolyForm Noncommercial"), "Unexpected project licence");
        Ok(())
    }

    fn install(root: &RegKey, dir: &Path) -> Result<()> {
        let path = dir.to_str().context("Invalid install path")?;
        ensure!(!path.contains(';'), "The install path contains a semicolon");
        let parent = dir.parent().context("Missing installation directory")?;
        fs::create_dir_all(parent)?;
        let stage = tempfile::tempdir_in(parent)?;
        let new = stage.path().join("new");
        let old = stage.path().join("previous");
        unpack(&new)?;
        fs::copy(env::current_exe()?, new.join(SETUP))?;
        let (environment, _) = root.create_subkey("Environment")?;
        let upgrading = dir.exists();
        if upgrading {
            ensure!(dir.join(SETUP).is_file() && !dir.symlink_metadata()?.file_type().is_symlink(), "The destination is already in use");
            // Keep anything outside the package, including user-created files.
            for file in walkdir::WalkDir::new(dir).min_depth(1) {
                let file = file?;
                let target = new.join(file.path().strip_prefix(dir)?);
                ensure!(!file.file_type().is_symlink(), "Unexpected link in the install folder");
                if file.file_type().is_dir() {
                    fs::create_dir_all(&target)?;
                } else if !target.exists() {
                    fs::copy(file.path(), target)?;
                }
            }
            fs::rename(dir, &old).context("Close any running copies of xmas and try again")?;
        }
        let result = (|| -> Result<()> {
            fs::rename(&new, dir)?;
            let (app, _) = root.create_subkey(ENTRY)?;
            app.set_value("DisplayName", &"xmas")?;
            app.set_value("DisplayVersion", &VERSION)?;
            app.set_value("Publisher", &"PhoenixxLabs")?;
            app.set_value("InstallLocation", &path)?;
            app.set_value("UninstallString", &format!(r#""{path}\{SETUP}" --uninstall"#))?;
            app.set_value("NoModify", &1u32)?;
            app.set_value("NoRepair", &1u32)?;
            let owned = app.get_value::<u32, _>("PathAdded").unwrap_or(0);
            if owned == 0 {
                app.set_value("PathAdded", &0u32)?;
            }
            if user_path(&environment, path, true)?
                && let Err(err) = app.set_value("PathAdded", &1u32)
            {
                let _ = user_path(&environment, path, false);
                return Err(err.into());
            }
            Ok(())
        })();
        if result.is_err() {
            if dir.exists() {
                let _ = fs::rename(dir, &new);
            }
            if upgrading {
                if fs::rename(&old, dir).is_err() {
                    let backup = stage.keep();
                    anyhow::bail!("Previous installation retained at {}", backup.display())
                }
            } else {
                let _ = root.delete_subkey(ENTRY);
            }
        }
        result
    }

    fn uninstall(root: &RegKey, dir: &Path) -> Result<()> {
        let app = root.open_subkey(ENTRY)?;
        let path: String = app.get_value("InstallLocation")?;
        ensure!(Path::new(&path) == dir, "Installation path mismatch");
        let archive = ZipArchive::new(Cursor::new(PACKAGE))?;
        let mut folders = vec![];
        for name in archive.file_names() {
            let file = dir.join(&*name?);
            match fs::remove_file(&file) {
                Ok(()) => (),
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(e) => return Err(e).context("Close xmas and try again"),
            }
            if let Some(parent) = file.parent() {
                folders.push(parent.to_owned())
            }
        }
        if app.get_value::<u32, _>("PathAdded")? == 1 {
            let (key, _) = root.create_subkey("Environment")?;
            user_path(&key, &path, false)?;
        }
        drop(app);
        let temp = tempfile::tempdir_in(dir.parent().unwrap())?;
        fs::rename(dir.join(SETUP), temp.path().join(SETUP))?;
        root.delete_subkey(ENTRY)?;
        folders.sort();
        folders.dedup();
        for folder in folders.into_iter().rev() {
            let _ = fs::remove_dir(folder);
        }
        let _ = fs::remove_dir(dir.join("licences"));
        let _ = fs::remove_dir(dir);
        Ok(())
    }

    // Exercise setup against a temporary registry subtree, never the real PATH or app entry.
    fn verify(expected: PathBuf) -> Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().join("test install");
        let user = RegKey::predef(HKEY_CURRENT_USER);
        let name = format!(r"Software\xmas-setup-test-{}", temp.path().file_name().unwrap().to_string_lossy());
        let (root, disposition) = user.create_subkey(&name)?;
        ensure!(disposition == REG_CREATED_NEW_KEY, "Test key already exists");
        let result = (|| -> Result<()> {
            let (environment, _) = root.create_subkey("Environment")?;
            environment.set_value("Path", &r"C:\example")?;
            install(&root, &dir)?;
            ensure!(fs::read(dir.join("xmas.exe"))? == fs::read(expected)?, "Embedded binary mismatch");
            fs::write(dir.join("personal.txt"), "keep")?;
            install(&root, &dir)?;
            let path: String = environment.get_value("Path")?;
            ensure!(path == format!(r"{};C:\example", dir.display()), "Incorrect PATH on upgrade");
            uninstall(&root, &dir)?;
            ensure!(!dir.join("xmas.exe").exists() && dir.join("personal.txt").exists(), "Incorrect removal");
            ensure!(environment.get_value::<String, _>("Path")? == r"C:\example", "PATH restoration failed");
            Ok(())
        })();
        drop(root);
        user.delete_subkey_all(name)?;
        result
    }

    pub fn run() -> Result<()> {
        let arg = env::args_os().nth(1);
        if arg.as_deref() == Some("--verify".as_ref()) {
            return verify(env::args_os().nth(2).context("Supply the tested binary")?.into());
        }
        let dir = PathBuf::from(env::var_os("LOCALAPPDATA").context("Missing LOCALAPPDATA")?).join(r"Programs\PhoenixxLabs\xmas");
        let user = RegKey::predef(HKEY_CURRENT_USER);
        if arg.as_deref() == Some("--uninstall".as_ref()) {
            if message("Remove xmas from this account? Your settings and agent sessions will be kept.", MB_YESNO | MB_ICONQUESTION) != IDYES
            {
                return Ok(());
            }
            uninstall(&user, &dir)?;
            notify();
            message("xmas has been removed.", MB_OK | MB_ICONINFORMATION);
        } else {
            let action = if dir.join(SETUP).exists() { "Update" } else { "Install" };
            let prompt = format!(
                "{action} xmas {VERSION} for this account and add it to PATH?\n\n{}\n\nxmas-cli by Phoenixx · PolyForm Noncommercial 1.0.0\n\nUse xmas --safe to keep agent approval prompts.",
                dir.display()
            );
            if message(&prompt, MB_YESNO | MB_ICONQUESTION) != IDYES {
                return Ok(());
            }
            install(&user, &dir)?;
            notify();
            message(
                "xmas is ready. Open a new terminal and run:\n\nxmas --safe\n\nFor Codex, run xmas --codex --safe.",
                MB_OK | MB_ICONINFORMATION,
            );
        }
        Ok(())
    }

    #[test]
    fn path_is_idempotent_and_preserves_other_entries() {
        let path = r"%USERPROFILE%\bin;C:\tools;C:\xmas-old";
        let updated = edit_path(path, r"C:\xmas", true);
        assert_eq!(edit_path(&updated, r"c:\XMAS", true), updated);
        assert_eq!(edit_path(&updated, r"C:\xmas", false), path);
        assert_eq!(edit_path("", r"C:\xmas", true), r"C:\xmas");
    }
}
