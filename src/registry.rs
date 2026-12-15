use crate::*;
use anyhow::{Context, Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, path::Path, time::Duration};

#[derive(Default, Clone, Serialize, Deserialize, JsonSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct Registry {
    pub format: u16,
    pub entries: Vec<Listing>,
}
#[derive(Clone, Serialize, Deserialize, JsonSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    pub id: String,
    pub version: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub difficulty: String,
    pub author: String,
    pub license: String,
    pub prerequisites: Vec<String>,
    pub tags: Vec<String>,
    pub minutes: u32,
    pub package: String,
    pub sha256: String,
}
pub fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
pub fn remote() -> Option<String> {
    std::env::var("HALL_PASS_REGISTRY")
        .ok()
        .or_else(|| std::fs::read_to_string(home().join("registry-url.txt")).ok())
        .map(|x| x.trim().to_owned())
        .filter(|x| !x.is_empty())
}
// Check the literal input before handing it to a URL parser that may normalize
// dot segments, backslashes, credentials or an explicit default port.
fn github_path(url: &str, pinned: bool) -> Result<()> {
    let path = url
        .strip_prefix("https://raw.githubusercontent.com/")
        .context("use a direct HTTPS raw.githubusercontent.com URL")?;
    let mut segments = path.split('/');
    let clean = |s: &str| {
        !matches!(s, "" | "." | "..")
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    };
    let owner = segments.next().unwrap_or_default();
    let repo = segments.next().unwrap_or_default();
    let revision = segments.next().unwrap_or_default();
    ensure!(
        clean(owner)
            && owner
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && clean(repo)
            && clean(revision)
            && segments.clone().next().is_some()
            && segments.all(clean)
            && path.ends_with(".json"),
        "invalid GitHub JSON path"
    );
    if pinned {
        ensure!(
            revision.len() == 40 && revision.bytes().all(|b| b.is_ascii_hexdigit()),
            "pin the package to a full GitHub commit"
        );
    }
    Ok(())
}
/// Refuse remote access at the transport boundary. Local catalogs, cached
/// listings and all exercise types work without constructing an HTTP client.
pub fn offline() -> bool {
    std::env::var("HALL_PASS_OFFLINE").is_ok_and(|value| value == "1")
}
fn download(url: &str) -> Result<Vec<u8>> {
    ensure!(!offline(), "Offline mode is on. Use a local JSON package.");
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(12)))
        .max_redirects(0)
        .build();
    let mut response = ureq::Agent::new_with_config(config).get(url).call()?;
    ensure!(
        response.status() == 200,
        "registry HTTP {}",
        response.status()
    );
    Ok(response.body_mut().with_config().limit(MAX).read_to_vec()?)
}
impl Registry {
    pub fn parse_manifest(b: &[u8]) -> Result<Self> {
        let r: Self = decode(b)?;
        ensure!(
            r.format == 1 && r.entries.len() <= 2000,
            "expected registry format 1, max 2000 entries"
        );
        let mut ids = HashSet::new();
        for e in &r.entries {
            e.validate()?;
            ensure!(ids.insert(&e.id), "duplicate ID {}", e.id);
        }
        Ok(r)
    }
    fn cache_for(source: Option<&str>) -> std::path::PathBuf {
        let root = match source {
            Some(url) => home().join("registry").join(digest(url.as_bytes())),
            None => home(),
        };
        root.join("catalog.json")
    }
    pub fn cache() -> std::path::PathBuf {
        Self::cache_for(remote().as_deref())
    }
    pub fn cached() -> Self {
        let source = remote();
        let cache = Self::cache_for(source.as_deref());
        let bundled = resources().join("registry/catalog.json");
        Self::cached_from(&cache, &bundled, source.is_some())
    }
    pub fn cached_from(cache: &Path, bundled: &Path, is_remote: bool) -> Self {
        read(cache)
            .and_then(|b| Self::load_for(&b, is_remote))
            .or_else(|_| Self::load_for(&read(bundled)?, false))
            .unwrap_or_default()
    }
    fn load_for(bytes: &[u8], is_remote: bool) -> Result<Self> {
        let r = Self::parse_manifest(bytes)?;
        ensure!(
            r.entries
                .iter()
                .all(|e| e.package.starts_with("https://") == is_remote),
            "remote catalogs require pinned URLs and local catalogs require relative paths"
        );
        Ok(r)
    }
    pub fn refresh(fetch: impl FnOnce() -> Result<Vec<u8>>, cache: &Path) -> Result<Self> {
        let b = fetch()?;
        let r = Self::parse_manifest(&b)?;
        atomic(cache, &b)?;
        Ok(r)
    }
    pub fn sync_with(
        source: Option<&str>,
        cache: &Path,
        bundled: &Path,
        fetch: impl FnOnce(&str) -> Result<Vec<u8>>,
    ) -> Result<Self> {
        let bytes = match source {
            Some(url) => {
                github_path(url, false)?;
                fetch(url)?
            }
            None => read(bundled)?,
        };
        let r = Self::load_for(&bytes, source.is_some())?;
        atomic(cache, &bytes)?;
        Ok(r)
    }
    pub fn sync() -> Result<Self> {
        let remote = remote();
        let source = remote.as_deref();
        Self::sync_with(
            source,
            &Self::cache_for(source),
            &resources().join("registry/catalog.json"),
            download,
        )
    }
}
impl Listing {
    fn validate(&self) -> Result<()> {
        ensure!(
            namespace(&self.id) && !self.id.starts_with("org.hallpass."),
            "invalid or reserved ID {}",
            self.id
        );
        semver::Version::parse(&self.version)?;
        ensure!(
            self.sha256.len() == 64
                && self
                    .sha256
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "bad SHA-256 for {}",
            self.id
        );
        ensure!(
            self.minutes > 0
                && matches!(
                    self.difficulty.as_str(),
                    "Beginner" | "Intermediate" | "Advanced" | "Mixed"
                )
                && [
                    &self.title,
                    &self.description,
                    &self.category,
                    &self.author,
                    &self.license
                ]
                .iter()
                .all(|v| !v.trim().is_empty()),
            "invalid catalog metadata for {}",
            self.id
        );
        if self.package.starts_with("https://") {
            github_path(&self.package, true)?
        } else {
            ensure!(
                self.package == format!("packages/{}.json", self.id),
                "use packages/{}.json",
                self.id
            )
        }
        Ok(())
    }
    pub fn fetch(&self, root: &Path) -> Result<Vec<u8>> {
        self.fetch_with(root, download)
    }
    pub fn fetch_with(
        &self,
        root: &Path,
        fetch: impl FnOnce(&str) -> Result<Vec<u8>>,
    ) -> Result<Vec<u8>> {
        self.validate()?;
        let b = if self.package.starts_with("https://") {
            fetch(&self.package)?
        } else {
            ensure!(
                !root.join("packages").is_symlink(),
                "use a regular packages directory"
            );
            read(&root.join(&self.package))?
        };
        ensure!(b.len() as u64 <= MAX, "package exceeds 16 MiB");
        ensure!(
            digest(&b) == self.sha256,
            "{} • SHA-256 mismatch. Refresh the catalog",
            self.id
        );
        let m = parse(&b, false).context("package invalid")?;
        ensure!(
            m.details() == self.details(),
            "{} • catalog metadata differs from package",
            self.id
        );
        Ok(b)
    }
}
