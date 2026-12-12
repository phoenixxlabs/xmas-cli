//! Stable release filenames and Cargo targets for native builds.
pub fn target() -> (&'static str, &'static str) {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => ("x86_64-pc-windows-msvc", "xmas-setup.exe"),
        ("linux", "x86_64") => ("x86_64-unknown-linux-gnu", "xmas-linux-x64.zip"),
        ("linux", "aarch64") => ("aarch64-unknown-linux-gnu", "xmas-linux-arm64.zip"),
        ("macos", "x86_64") => ("x86_64-apple-darwin", "xmas-macos-x64.zip"),
        ("macos", "aarch64") => ("aarch64-apple-darwin", "xmas-macos-arm64.zip"),
        _ => ("", ""),
    }
}
