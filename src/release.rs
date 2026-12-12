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
pub struct Asset {
    pub name: String,
    pub size: u64,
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
        self.archive()?;
        stable_tag(&self.tag_name)
    }

    pub fn archive(&self) -> Option<&Asset> {
        let version = stable_tag(&self.tag_name)?;
        let platform = crate::platform::target().1;
        if self.draft || self.prerelease || platform.is_empty() {
            return None;
        }
        let name = archive_name(platform, version);
        let mut matching = self.assets.iter().filter(|a| a.name == name);
        let asset = matching.next()?;
        if matching.next().is_some() || !(1..=64 * 1024 * 1024).contains(&asset.size) {
            return None;
        }
        asset.sha256()?;
        Some(asset)
    }
}

fn archive_name(platform: &str, version: &str) -> String {
    if platform == "xmas-setup.exe" { format!("xmas-cli-v{version}-windows-x64.zip") } else { platform.to_owned() }
}

impl Asset {
    pub fn sha256(&self) -> Option<&str> {
        let hash = self.digest.as_deref()?.strip_prefix("sha256:")?;
        (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then_some(hash)
    }
}

#[test]
fn only_stable_releases_with_one_valid_archive() {
    let valid = serde_json::json!({"tag_name":"v1.2.3","draft":false,"prerelease":false,
        "assets":[{"name":archive_name(crate::platform::target().1,"1.2.3"),"size":1000,"digest":format!("sha256:{}", "c".repeat(64))}]});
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
