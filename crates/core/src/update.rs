//! Compares the latest GitHub release with the installed version.

use serde::Deserialize;

/// Only APKs published on this project's own releases are ever offered.
const DOWNLOAD_PREFIX: &str = "https://github.com/sarunk21/kotodama/releases/download/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppUpdate {
    pub version: String,
    pub apk_url: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    browser_download_url: String,
}

fn version(text: &str) -> Option<[u32; 3]> {
    let mut parts = text.trim().trim_start_matches('v').split('.');
    let mut next = || parts.next()?.parse().ok();
    let found = [next()?, next()?, next()?];
    parts.next().is_none().then_some(found)
}

/// Reads GitHub's "latest release" JSON. `None` when it is not a newer APK release.
pub fn newer_release(json: &str, current: &str) -> Option<AppUpdate> {
    let release: Release = serde_json::from_str(json).ok()?;
    if release.draft || release.prerelease {
        return None;
    }
    let found = version(&release.tag_name)?;
    if found <= version(current)? {
        return None;
    }
    let apk_url = release
        .assets
        .into_iter()
        .map(|a| a.browser_download_url)
        .find(|u| u.starts_with(DOWNLOAD_PREFIX) && u.ends_with(".apk"))?;
    Some(AppUpdate {
        version: found.map(|n| n.to_string()).join("."),
        apk_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, url: &str) -> String {
        format!(r#"{{"tag_name":"{tag}","assets":[{{"browser_download_url":"{url}"}}]}}"#)
    }

    #[test]
    fn offers_only_newer_apks_from_this_repository() {
        let ours = format!("{DOWNLOAD_PREFIX}v0.12.0/kotodama.apk");
        let found = newer_release(&release("v0.12.0", &ours), "0.11.4").expect("newer");
        assert_eq!(found.version, "0.12.0");
        assert_eq!(found.apk_url, ours);
        assert!(newer_release(&release("v0.11.10", &ours), "0.11.9").is_some());
        assert!(newer_release(&release("v0.10.1", &ours), "0.11.4").is_none());
        assert!(newer_release(&release("v0.11.4", &ours), "0.11.4").is_none());
        let other = "https://example.com/kotodama.apk";
        assert!(newer_release(&release("v9.0.0", other), "0.11.4").is_none());
        assert!(newer_release(r#"{"message":"Not Found"}"#, "0.11.4").is_none());
    }
}
