//! Validate the common PhoenixxLabs CDN and GitHub release format.
use serde::Deserialize;

pub const REPO: &str = "phoenixxlabs/xmas-cli";
pub const CDN: &str = "https://cdn.phoenixxlabs.com/xmas-cli/latest.json";

#[derive(Deserialize)]
pub struct Release {
    pub tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}

pub fn stable_tag(tag: &str) -> Option<&str> {
    let version = tag.strip_prefix('v')?;
    let mut parts = version.split('.');
    for _ in 0..3 {
        let part = parts.next()?;
        if part.is_empty() || part.len() > 9 || (part.len() > 1 && part.starts_with('0')) || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
    }
    parts.next().is_none().then_some(version)
}

impl Release {
    pub fn version(&self) -> Option<&str> {
        let mut installers = self.assets.iter().filter(|a| a.name == crate::platform::target().1);
        let installer = installers.next()?;
        let hash = installer.digest.as_deref()?.strip_prefix("sha256:")?;
        if self.draft
            || self.prerelease
            || installers.next().is_some()
            || !(1..=64 * 1024 * 1024).contains(&installer.size)
            || hash.len() != 64
            || !hash.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return None;
        }
        stable_tag(&self.tag_name)
    }
}

#[test]
fn only_stable_releases_with_one_valid_installer() {
    let valid = serde_json::json!({"tag_name":"v1.2.3","draft":false,"prerelease":false,
        "assets":[{"name":crate::platform::target().1,"size":1000,"digest":format!("sha256:{}", "c".repeat(64))}]});
    let version = |data| serde_json::from_value::<Release>(data).unwrap().version().map(String::from);
    assert_eq!(version(valid.clone()).as_deref(), Some("1.2.3"));
    for key in ["draft", "prerelease"] {
        let mut bad = valid.clone();
        bad[key] = true.into();
        assert!(version(bad).is_none());
    }
    for tag in ["v0.1.0-beta.1", "v01.1.0", "v1.0.0/other", "v1.0", "1.0.0"] {
        assert!(stable_tag(tag).is_none());
    }
    let mut bad = valid.clone();
    bad["assets"][0]["digest"] = "sha256:bad".into();
    assert!(version(bad).is_none());
    let mut duplicate = valid.clone();
    duplicate["assets"].as_array_mut().unwrap().push(valid["assets"][0].clone());
    assert!(version(duplicate).is_none());
}
