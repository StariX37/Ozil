//! Updates: read the latest release on GitHub, download its installer, and match the SHA-256 digest. The repository
//! address comes from `repository` in Cargo.toml, and the installer is named after the version of the release.
use crate::google::{http, sha256};
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct News {
    pub version: String,
    /// The installer file name of this release, e.g. `Ozil_v1.0.2.exe`.
    pub setup: String,
    url: String,
    sha: String,
}

pub enum Msg {
    News(News),
    Ready(PathBuf),
    Failed(String),
}

/// The installer file name that `build.ps1` writes for a version: 1.0.2 gives Ozil_v1.0.2.exe.
fn setup_name(version: &str) -> String {
    format!("Ozil_v{version}.exe")
}

/// (release API address, trusted prefix of download addresses)
pub fn source() -> Option<(String, String)> {
    if let Some(t) = option_env!("MADIFY_UJI_UPDATE") {
        return Some((format!("{t}latest"), t.into())); // only for test builds
    }
    let repo = env!("CARGO_PKG_REPOSITORY").trim_end_matches('/');
    let path = repo.strip_prefix("https://github.com/")?;
    Some((format!("https://api.github.com/repos/{path}/releases/latest"), format!("{repo}/releases/download/")))
}

fn numbers(v: &str) -> Option<[u32; 3]> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let mut n = [0; 3];
    for (i, p) in v.split('.').enumerate() {
        *n.get_mut(i)? = p.parse().ok()?;
    }
    Some(n)
}

/// True when `new` is newer than `now`. An unreadable version does not count as newer.
fn newer(new: &str, now: &str) -> bool {
    matches!((numbers(new), numbers(now)), (Some(a), Some(b)) if a > b)
}

/// The digest GitHub keeps for an asset: a `sha256:` prefix followed by 64 hex digits. Anything else is refused.
fn digest(a: &serde_json::Value) -> Option<String> {
    let hex = a.get("digest")?.as_str()?.strip_prefix("sha256:")?;
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex.to_ascii_lowercase())
}

/// The latest release, when it is newer than this version and its version-matched installer sits on the trusted
/// host with a usable digest.
pub fn check(api: &str, trusted: &str) -> Option<News> {
    let raw = http("GET", api, "Accept: application/vnd.github+json", &[]).ok()?;
    let v: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    let tag = v.get("tag_name")?.as_str()?;
    if !newer(tag, env!("CARGO_PKG_VERSION")) {
        return None;
    }
    let version = tag.trim().trim_start_matches(['v', 'V']);
    let setup = setup_name(version);
    let a = v.get("assets")?.as_array()?.iter().find(|a| a.get("name").and_then(|n| n.as_str()) == Some(setup.as_str()))?;
    let url = a.get("browser_download_url")?.as_str()?;
    let sha = digest(a)?;
    let ok = url.to_ascii_lowercase().starts_with(&trusted.to_ascii_lowercase());
    ok.then(|| News { version: version.into(), setup, url: url.into(), sha })
}

/// Download the installer into `dir` under its version-specific name. A file whose digest does not match is never written.
pub fn fetch(n: &News, dir: &Path) -> Result<PathBuf, String> {
    let raw = http("GET", &n.url, "", &[])?;
    let got: String = sha256(&raw).iter().map(|b| format!("{b:02x}")).collect();
    if got != n.sha {
        return Err("SHA-256".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let file = dir.join(&n.setup);
    std::fs::write(&file, raw).map_err(|e| e.to_string())?;
    Ok(file)
}

#[cfg(test)]
#[path = "update_test.rs"]
mod tests;
