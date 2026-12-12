//! In-place upgrades. Only a verified platform archive can supply the new binary.
use crate::release::{Asset, REPO, Release};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Read, Seek, Write},
    path::Path,
    process::Command,
    time::Duration,
};
use zip::ZipArchive;

const MAX_EXE: u64 = 64 * 1024 * 1024;

fn verified_archive(mut input: impl Read, asset: &Asset) -> Result<fs::File> {
    let mut archive = tempfile::tempfile()?;
    let mut hash = Sha256::new();
    let mut total = 0;
    let mut buf = [0; 32768];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        ensure!(total <= asset.size, "download exceeds advertised size");
        hash.update(&buf[..n]);
        archive.write_all(&buf[..n])?;
    }
    ensure!(total == asset.size, "incomplete download");
    use std::fmt::Write as _;
    let mut digest = String::with_capacity(64);
    for byte in hash.finalize() {
        write!(digest, "{byte:02x}")?;
    }
    ensure!(asset.sha256().is_some_and(|s| s.eq_ignore_ascii_case(&digest)), "SHA-256 mismatch");
    archive.rewind()?;
    Ok(archive)
}

fn download(url: &str, asset: &Asset) -> Result<fs::File> {
    let mut response = ureq::get(url)
        .header("User-Agent", concat!("xmas-cli/", env!("CARGO_PKG_VERSION")))
        .config()
        .timeout_global(Some(Duration::from_secs(90)))
        .build()
        .call()?;
    ensure!(response.status().as_u16() == 200, "unexpected download response");
    verified_archive(response.body_mut().as_reader(), asset)
}

fn extract(archive: fs::File, path: &Path) -> Result<()> {
    let mut zip = ZipArchive::new(archive)?;
    let name = if cfg!(windows) { "xmas.exe" } else { "xmas" };
    let mut entry = zip.by_name(name)?;
    let size = entry.size();
    ensure!(entry.is_file() && (1..=MAX_EXE).contains(&size), "invalid executable entry");
    let mut file = fs::File::create_new(path)?;
    ensure!(io::copy(&mut entry.by_ref().take(size + 1), &mut file)? == size, "invalid executable length");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o755))?;
    }
    file.sync_all()?;
    Ok(())
}

fn verify(path: &Path, version: &str) -> Result<()> {
    let result = Command::new(path)
        .arg("--xmas-version")
        .env("XMAS_NO_UPDATE_CHECK", "1")
        .env("XMAS_HOME", path.parent().context("missing staging folder")?)
        .output()?;
    ensure!(
        result.status.success() && String::from_utf8_lossy(&result.stdout).trim() == format!("xmas {version}"),
        "downloaded xmas failed its version check"
    );
    Ok(())
}

#[cfg(windows)]
fn replace(exe: &Path, staged: &Path, version: &str) -> Result<()> {
    // Windows cannot overwrite a running executable. Keep a recovery copy
    // until the replacement and cleanup helper have both been staged.
    let backup = staged.with_file_name("previous.exe");
    fs::copy(exe, &backup)?;
    if let Err(err) = self_replace::self_replace(staged) {
        if !exe.exists() {
            fs::rename(&backup, exe).context("could not restore previous executable")?;
        }
        return Err(err.into());
    }
    use winreg::{RegKey, enums::*};
    let entry = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\PhoenixxLabs.xmas";
    if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(entry, KEY_READ | KEY_SET_VALUE)
        && let Ok(folder) = key.get_value::<String, _>("InstallLocation")
        && Path::new(&folder).join("xmas.exe").canonicalize().ok() == Some(exe.to_owned())
        && let Err(err) = key.set_value("DisplayVersion", &version)
    {
        eprintln!("xmas: could not refresh the version in Windows Settings: {err}");
    }
    Ok(())
}

#[cfg(unix)]
fn replace(exe: &Path, staged: &Path, _: &str) -> Result<()> {
    // Both paths are on the same filesystem. Existing sessions keep their inode.
    fs::rename(staged, exe)?;
    Ok(())
}

pub fn install(release: &Release, cdn: bool) -> Result<()> {
    let version = release.version().context("invalid release")?;
    let asset = release.archive().context("missing platform archive")?;
    let exe = env::current_exe()?.canonicalize()?;
    let parent = exe.parent().context("missing executable directory")?;
    let stage = tempfile::Builder::new()
        .prefix(".xmas-update-")
        .tempdir_in(parent)
        .with_context(|| format!("cannot stage an update in {}", parent.display()))?;
    let staged = stage.path().join(if cfg!(windows) { "xmas.exe" } else { "xmas" });
    println!("Downloading {} ({} bytes)...", asset.name, asset.size);
    let github = || download(&format!("https://github.com/{REPO}/releases/download/v{version}/{}", asset.name), asset);
    let archive = if cdn {
        download(&format!("https://cdn.phoenixxlabs.com/xmas-cli/{version}/{}", asset.name), asset).or_else(|err| {
            eprintln!("CDN download failed ({err}). Retrying the same digest on GitHub.");
            github()
        })?
    } else {
        github()?
    };
    extract(archive, &staged)?;
    verify(&staged, version)?;
    println!("Verified SHA-256 and version. Installing to {}", exe.display());
    if let Err(err) = replace(&exe, &staged, version) {
        if !exe.exists() {
            return Err(err).with_context(|| format!("recovery files kept at {}", stage.keep().display()));
        }
        return Err(err).context("could not replace xmas");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_corrupt_incomplete_and_oversized_downloads() {
        let asset: Asset = serde_json::from_value(serde_json::json!({
            "name":"test.zip","size":3,
            "digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        }))
        .unwrap();
        assert!(verified_archive(&b"abc"[..], &asset).is_ok());
        for bad in ["abd", "ab", "abcd"] {
            assert!(verified_archive(bad.as_bytes(), &asset).is_err());
        }
    }

    #[test]
    fn stage_only_the_platform_binary() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("staged");
        let mut zip = zip::ZipWriter::new(tempfile::tempfile()?);
        let opts = zip::write::SimpleFileOptions::default();
        zip.start_file("ignored", opts)?;
        zip.start_file(if cfg!(windows) { "xmas.exe" } else { "xmas" }, opts)?;
        zip.write_all(b"test")?;
        extract(zip.finish()?, &path)?;
        assert_eq!(fs::read(&path)?, b"test");
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        assert!(verify(&path, "1.2.3").is_err());
        Ok(())
    }
}
