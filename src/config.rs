//! Layer preset values, user settings and command-line overrides over the embedded defaults.

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    sync::OnceLock,
};
use unicode_width::UnicodeWidthChar;

pub static LOG: OnceLock<PathBuf> = OnceLock::new();
pub fn log(msg: impl std::fmt::Display) {
    if let Some(p) = LOG.get() {
        if let Some(d) = p.parent() {
            let _ = fs::create_dir_all(d);
        }
        if let Ok(mut f) = fs::OpenOptions::new().append(true).create(true).open(p) {
            let _ = writeln!(f, "{} {msg}", chrono::Local::now().to_rfc3339());
        }
    }
}

pub fn home(name: &str) -> PathBuf {
    let key = match name {
        "claude" => "CLAUDE_CONFIG_DIR",
        "codex" => "CODEX_HOME",
        _ => "XMAS_HOME",
    };
    env::var_os(key)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| env::home_dir().expect("home directory").join(format!(".{name}")))
}

pub fn path() -> PathBuf {
    home("xmas").join("config.json")
}

pub fn read() -> Result<Value> {
    let p = path();
    match fs::read(&p) {
        Ok(b) => {
            let v: Value = serde_json::from_slice(&b).with_context(|| format!("invalid JSON in {}", p.display()))?;
            ensure!(v.is_object(), "expected a JSON object in {}", p.display());
            Ok(v)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(e.into()),
    }
}

pub fn save(p: &Path, data: &str) -> Result<()> {
    if fs::read(p).is_ok_and(|b| b == data.as_bytes()) {
        return Ok(());
    }
    let parent = p.parent().context("missing parent")?;
    fs::create_dir_all(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(data.as_bytes())?;
    tmp.persist(p)?;
    Ok(())
}

#[derive(Deserialize)]
pub struct Toggle {
    pub enabled: bool,
}

#[derive(Deserialize)]
pub struct Snow {
    pub enabled: bool,
    pub density: f64,
    pub wind: f64,
    pub clearance: usize,
    pub drift: bool,
    pub glyphs: HashMap<String, String>,
}

#[derive(Deserialize)]
pub struct Lights {
    pub enabled: bool,
    pub spacing: usize,
}

#[derive(Deserialize)]
pub struct Band {
    pub enabled: bool,
    pub text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Schedule {
    pub enabled: bool,
    pub min_gap: f64,
    pub max_gap: f64,
    #[serde(default)]
    pub items: bool,
}

impl Schedule {
    pub fn gap(&self) -> f64 {
        self.min_gap + fastrand::f64() * (self.max_gap - self.min_gap)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Claude {
    pub bin: Option<PathBuf>,
    pub inject_settings: bool,
    pub settings: Value,
}

#[derive(Deserialize)]
pub struct Codex {
    pub bin: Option<PathBuf>,
    pub logo: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub preset: String,
    pub fps: u64,
    pub snow: Snow,
    pub lights: Lights,
    pub band: Band,
    pub logo: Toggle,
    pub words: Toggle,
    pub flyby: Schedule,
    pub visit: Schedule,
    pub burst: bool,
    pub toast: bool,
    pub update_check: bool,
    pub title_prefix: String,
    pub agent: String,
    pub yolo: bool,
    pub claude: Claude,
    pub codex: Codex,
    pub hotkeys: HashMap<String, String>,
}

fn overlay(base: &mut Value, src: &Value, prefix: &str) {
    let Some(map) = src.as_object() else { return };
    for (k, v) in map {
        let Some(old) = base.get_mut(k) else {
            log(format!("unknown option {prefix}{k}"));
            continue;
        };
        if old.is_object() && v.is_object() && k != "settings" {
            overlay(old, v, &format!("{prefix}{k}."))
        } else if (old.is_null() && v.is_string())
            || (old.is_number() && v.is_number())
            || std::mem::discriminant(old) == std::mem::discriminant(v)
        {
            *old = v.clone()
        } else {
            log(format!("wrong type for {prefix}{k}"))
        }
    }
}

pub fn resolve(file: &Value, preset: Option<&str>) -> Config {
    let mut base: Value = serde_json::from_str(include_str!("../assets/defaults.json")).unwrap();
    let presets: Value = serde_json::from_str(include_str!("../assets/presets.json")).unwrap();
    let name = preset.or(file["preset"].as_str()).unwrap_or("max");
    let name = if presets.get(name).is_some() { name } else { "festive" };
    overlay(&mut base, &presets[name], "");
    overlay(&mut base, file, "");
    base["preset"] = json!(name);
    if base["agent"] != "codex" {
        base["agent"] = json!("claude")
    }
    for (key, min, max) in [("/fps", 1., 60.), ("/snow/clearance", 0., 6.), ("/lights/spacing", 3., 30.)] {
        let v = base.pointer_mut(key).unwrap();
        *v = json!(v.as_f64().unwrap().round().clamp(min, max) as usize);
    }
    let mut c: Config = serde_json::from_value(base).unwrap();
    c.snow.density = c.snow.density.clamp(0., 0.1);
    for (k, d) in [("far", "·"), ("mid", "*"), ("near", "✶")] {
        let s = c.snow.glyphs.get_mut(k).unwrap();
        if s.chars().count() != 1 || s.chars().next().and_then(UnicodeWidthChar::width) != Some(1) {
            *s = d.into()
        }
    }
    for a in [&mut c.visit, &mut c.flyby] {
        a.min_gap = a.min_gap.max(10.);
        a.max_gap = a.max_gap.max(a.min_gap)
    }
    c
}

pub fn winter(c: &Config) -> Result<PathBuf> {
    let mut v: Value = serde_json::from_str(include_str!("../assets/winter.json"))?;
    v.as_object_mut().unwrap().extend(c.claude.settings.as_object().unwrap().clone());
    let p = home("xmas").join("claude-settings.json");
    save(&home("claude").join("themes/xmas-winter.json"), include_str!("../assets/xmas-winter.json"))?;
    save(&p, &serde_json::to_string_pretty(&v)?)?;
    Ok(p)
}

#[test]
fn validation() {
    let c = resolve(
        &json!({"fps":-5,"agent":"bad","snow":{"density":2,"glyphs":{"far":"界"}},"lights":{"spacing":false},"visit":{"maxGap":0},"claude":{"settings":{"extra":5}}}),
        Some("calm"),
    );
    assert_eq!((c.fps, c.agent.as_str(), c.lights.spacing), (1, "claude", 9));
    assert_eq!(c.snow.density, 0.1);
    assert_eq!(c.snow.glyphs["far"], "·");
    assert_eq!(c.visit.max_gap, c.visit.min_gap);
    assert_eq!(c.claude.settings["extra"], 5);
}
