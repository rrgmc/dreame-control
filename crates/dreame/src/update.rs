//! Tells the apps when a newer version of Dreame Control is out.
//!
//! Each release attaches `update.json` (the version, its notes and one download per platform).
//! GitHub serves the newest one, never a prerelease, at [`MANIFEST_URL`]. The apps fetch it at
//! most once a day ([`due`]), keep the text, and ask [`newer`] whether it names a version newer
//! than their own. A failed check stays silent: the apps try again the next day.

use anyhow::{Context, Result};
use std::cmp::Ordering;
use std::time::Duration;

/// Where the newest release's `update.json` is.
pub const MANIFEST_URL: &str = "https://github.com/rrgmc/dreame-control/releases/latest/download/update.json";

/// How long the apps wait between two checks, in seconds: one day.
pub const CHECK_EVERY_SECS: u64 = 24 * 60 * 60;

/// A newer version than the app's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    /// The version, such as `1.9.0`.
    pub version: String,
    /// What changed, as plain text; empty when the release has no notes of its own.
    pub notes: String,
    /// The release page.
    pub page: String,
    /// The download for this platform, when the release has one; otherwise the page.
    pub download: String,
}

/// Whether a check is due, `last` and `now` in seconds since 1970. A clock set back counts as due.
pub fn due(last: Option<u64>, now: u64) -> bool {
    match last {
        None => true,
        Some(last) => now < last || now - last >= CHECK_EVERY_SECS,
    }
}

/// Fetches the newest release's `update.json`, as text.
pub async fn fetch_manifest() -> Result<String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent(concat!("dreame-control/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let response = client.get(MANIFEST_URL).send().await.context("update check")?.error_for_status()?;
    let text = response.text().await?;
    // Only keep text that reads as a manifest, so a broken one is never stored.
    parse(&text)?;
    Ok(text)
}

/// The update `manifest` offers over `current`, for the platform this code runs on.
pub fn newer(manifest: &str, current: &str) -> Option<Update> {
    newer_for(manifest, current, std::env::consts::OS, std::env::consts::ARCH)
}

/// [`newer`] for the platform `os` and `arch` (names as in [`std::env::consts`]).
pub fn newer_for(manifest: &str, current: &str, os: &str, arch: &str) -> Option<Update> {
    let m = parse(manifest).ok()?;
    if m.prerelease || compare(&m.version, current)? != Ordering::Greater {
        return None;
    }
    let download = m
        .assets
        .iter()
        .find(|(k, _)| *k == format!("{os}-{arch}"))
        .or_else(|| m.assets.iter().find(|(k, _)| *k == os))
        .map(|(_, url)| url.clone())
        .unwrap_or_else(|| m.page.clone());
    Some(Update { version: m.version, notes: plain_notes(&m.notes), page: m.page, download })
}

struct Manifest {
    version: String,
    prerelease: bool,
    notes: String,
    page: String,
    assets: Vec<(String, String)>,
}

fn parse(text: &str) -> Result<Manifest> {
    let v: serde_json::Value = serde_json::from_str(text).context("update.json is not JSON")?;
    if v["schema"].as_u64() != Some(1) {
        anyhow::bail!("update.json has an unknown schema");
    }
    let field = |k: &str| v[k].as_str().map(str::to_string).with_context(|| format!("update.json has no {k}"));
    let assets = v["assets"]
        .as_object()
        .map(|o| o.iter().filter_map(|(k, a)| Some((k.clone(), a["url"].as_str()?.to_string()))).collect())
        .unwrap_or_default();
    Ok(Manifest {
        version: field("version")?,
        prerelease: v["prerelease"].as_bool().unwrap_or(false),
        notes: v["notes"].as_str().unwrap_or_default().to_string(),
        page: field("url")?,
        assets,
    })
}

/// Compares two semantic versions (`1.2.3`, `1.2.3-rc.1`); `None` when one does not parse.
/// A prerelease comes before its release.
pub fn compare(a: &str, b: &str) -> Option<Ordering> {
    let (a, b) = (Version::parse(a)?, Version::parse(b)?);
    Some(a.core.cmp(&b.core).then_with(|| match (&a.pre, &b.pre) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(x), Some(y)) => compare_pre(x, y),
    }))
}

struct Version {
    core: (u64, u64, u64),
    pre: Option<String>,
}

impl Version {
    fn parse(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('v');
        let s = s.split('+').next()?;
        let (core, pre) = match s.split_once('-') {
            Some((c, p)) => (c, Some(p.to_string())),
            None => (s, None),
        };
        let mut n = core.split('.').map(|p| p.parse::<u64>().ok());
        let core = (n.next()??, n.next()??, n.next()??);
        if n.next().is_some() {
            return None;
        }
        Some(Self { core, pre })
    }
}

/// Semantic versioning's order of prerelease parts: numbers by value and before words.
fn compare_pre(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.split('.'), b.split('.'));
    loop {
        match (x.next(), y.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(p), Some(q)) => {
                let o = match (p.parse::<u64>(), q.parse::<u64>()) {
                    (Ok(p), Ok(q)) => p.cmp(&q),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => p.cmp(q),
                };
                if o != Ordering::Equal {
                    return o;
                }
            }
        }
    }
}

/// The changelog section as plain text: headings without their `#`, bullets as `•`, and
/// Markdown links and code marks dropped.
fn plain_notes(md: &str) -> String {
    let mut out = Vec::new();
    for line in md.lines() {
        let t = line.trim_end();
        let t = if let Some(h) = t.trim_start().strip_prefix('#') { h.trim_start_matches('#').trim() } else { t };
        let t = match t.trim_start().strip_prefix("- ").or_else(|| t.trim_start().strip_prefix("* ")) {
            Some(rest) => format!("• {rest}"),
            None => t.to_string(),
        };
        out.push(t.replace('`', "").replace("**", ""));
    }
    out.join("\n").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r####"{
      "schema": 1, "version": "1.9.0", "tag": "v1.9.0", "published": "2026-12-20T10:00:00Z",
      "prerelease": false,
      "notes": "### Added\n\n- An update check, in `Settings`.\n",
      "url": "https://github.com/rrgmc/dreame-control/releases/tag/v1.9.0",
      "assets": {
        "android": {"name": "a.apk", "url": "https://x/a.apk", "sha256": "00", "size": 1},
        "windows-x86_64": {"name": "w.exe", "url": "https://x/w.exe", "sha256": "00", "size": 1},
        "macos-aarch64": {"name": "m.dmg", "url": "https://x/m.dmg", "sha256": "00", "size": 1}
      }
    }"####;

    #[test]
    fn versions_compare_as_semver() {
        assert_eq!(compare("1.9.0", "1.8.0"), Some(Ordering::Greater));
        assert_eq!(compare("1.10.0", "1.9.0"), Some(Ordering::Greater));
        assert_eq!(compare("v1.8.0", "1.8.0"), Some(Ordering::Equal));
        assert_eq!(compare("1.9.0-rc.1", "1.9.0"), Some(Ordering::Less));
        assert_eq!(compare("1.9.0-rc.10", "1.9.0-rc.2"), Some(Ordering::Greater));
        assert_eq!(compare("1.9.0-rc.1", "1.8.0"), Some(Ordering::Greater));
        assert_eq!(compare("1.9", "1.8.0"), None);
    }

    #[test]
    fn newer_version_links_this_platform() {
        let u = newer_for(MANIFEST, "1.8.0", "windows", "x86_64").unwrap();
        assert_eq!(u.version, "1.9.0");
        assert_eq!(u.download, "https://x/w.exe");
        assert_eq!(u.notes, "Added\n\n• An update check, in Settings.");
        assert_eq!(newer_for(MANIFEST, "1.8.0", "android", "aarch64").unwrap().download, "https://x/a.apk");
    }

    #[test]
    fn platform_without_a_download_links_the_page() {
        let u = newer_for(MANIFEST, "1.8.0", "linux", "x86_64").unwrap();
        assert_eq!(u.download, u.page);
    }

    #[test]
    fn same_or_older_or_prerelease_is_no_update() {
        assert_eq!(newer_for(MANIFEST, "1.9.0", "windows", "x86_64"), None);
        assert_eq!(newer_for(MANIFEST, "2.0.0", "windows", "x86_64"), None);
        let pre = MANIFEST.replace("\"prerelease\": false", "\"prerelease\": true");
        assert_eq!(newer_for(&pre, "1.8.0", "windows", "x86_64"), None);
        assert_eq!(newer_for("not json", "1.8.0", "windows", "x86_64"), None);
        assert_eq!(newer_for(&MANIFEST.replace("\"schema\": 1", "\"schema\": 2"), "1.8.0", "windows", "x86_64"), None);
    }

    #[test]
    fn a_check_is_due_once_a_day() {
        assert!(due(None, 1000));
        assert!(!due(Some(1000), 1000 + CHECK_EVERY_SECS - 1));
        assert!(due(Some(1000), 1000 + CHECK_EVERY_SECS));
        assert!(due(Some(1000), 10), "a clock set back");
    }
}
