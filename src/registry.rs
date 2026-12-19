use crate::*;
use anyhow::{Context, Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Default, Clone, Serialize, Deserialize, JsonSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct Registry {
    pub format: u16,
    pub entries: Vec<Listing>,
}
#[derive(Clone, Serialize, Deserialize, JsonSchema, Debug, PartialEq, Eq)]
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
pub const DEFAULT_CATALOG: &str = "https://raw.githubusercontent.com/SYMBaiEX/hall-pass-marketplace/published/catalog.github.json";
const OFFICIAL_PACKAGES: &str = "https://raw.githubusercontent.com/SYMBaiEX/hall-pass-marketplace/";

/// The signed iOS bundle contains the locked catalog and all offline packages.
#[cfg(target_os = "ios")]
pub fn checkout() -> Option<PathBuf> {
    Some(resources().join("marketplace"))
}

/// Local development is explicit. A checkout or symlink near the executable
/// never changes the registry trusted by an installed application.
#[cfg(not(target_os = "ios"))]
pub fn checkout() -> Option<PathBuf> {
    std::env::var_os("HALL_PASS_MARKETPLACE_DIR")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

pub fn remote() -> Option<String> {
    if checkout().is_some() {
        return None;
    }
    Some(
        std::env::var("HALL_PASS_REGISTRY")
            .ok()
            .or_else(|| std::fs::read_to_string(home().join("registry-url.txt")).ok())
            .map(|x| x.trim().to_owned())
            .filter(|x| !x.is_empty())
            .unwrap_or_else(|| DEFAULT_CATALOG.to_owned()),
    )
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
    let config = crate::http_config()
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
    fn cache_for(source: Option<&str>) -> PathBuf {
        // Keep the linked checkout, official feed, and each third party feed
        // separate. Never use an unrelated listing as an offline fallback.
        let key = match source {
            Some(url) => digest(url.as_bytes()),
            None => {
                let path = checkout().expect("local registry needs a checkout");
                let resolved = path.canonicalize().unwrap_or(path);
                digest(resolved.as_os_str().as_encoded_bytes())
            }
        };
        home().join("registry").join(key).join("catalog.json")
    }
    pub fn cache() -> PathBuf {
        Self::cache_for(remote().as_deref())
    }
    pub fn cached() -> Self {
        let source = remote();
        let cache = Self::cache_for(source.as_deref());
        Self::cached_from(&cache, source.as_deref(), checkout().as_deref())
    }
    pub fn cached_from(cache: &Path, source: Option<&str>, checkout: Option<&Path>) -> Self {
        if source.is_none()
            && let Some(root) = checkout
            && let Ok(registry) =
                read(&root.join("catalog.json")).and_then(|b| Self::load_for(&b, None))
        {
            return registry;
        }
        read(cache)
            .and_then(|b| Self::load_for(&b, source))
            .unwrap_or_default()
    }
    fn load_for(bytes: &[u8], source: Option<&str>) -> Result<Self> {
        let r = Self::parse_manifest(bytes)?;
        let mut revision = None;
        for e in &r.entries {
            ensure!(
                e.package.starts_with("https://") == source.is_some(),
                "remote catalogs require pinned URLs and local catalogs require relative paths"
            );
            if source == Some(DEFAULT_CATALOG) {
                let rev = e
                    .official_revision()
                    .context("unexpected marketplace package URL")?;
                ensure!(
                    *revision.get_or_insert(rev) == rev,
                    "mixed marketplace revisions"
                );
            } else if source.is_some() {
                ensure!(
                    !e.official(),
                    "custom registries cannot publish official modules"
                );
            }
        }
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
        local_catalog: &Path,
        fetch: impl FnOnce(&str) -> Result<Vec<u8>>,
    ) -> Result<Self> {
        let bytes = match source {
            Some(url) => {
                github_path(url, false)?;
                fetch(url)?
            }
            None => read(local_catalog)?,
        };
        let r = Self::load_for(&bytes, source)?;
        atomic(cache, &bytes)?;
        Ok(r)
    }
    pub fn sync() -> Result<Self> {
        let remote = remote();
        let source = remote.as_deref();
        Self::sync_with(
            source,
            &Self::cache_for(source),
            &checkout().unwrap_or_default().join("catalog.json"),
            download,
        )
    }
}
impl Listing {
    pub fn official(&self) -> bool {
        self.id.starts_with("org.hallpass.")
    }
    pub(crate) fn is_marketplace_source(&self) -> bool {
        !self.package.starts_with("https://") || self.official_revision().is_some()
    }
    // github_path() checks the full commit ID and literal URL syntax first.
    fn official_revision(&self) -> Option<&str> {
        let (commit, path) = self
            .package
            .strip_prefix(OFFICIAL_PACKAGES)?
            .split_once('/')?;
        (path == format!("packages/{}.json", self.id)).then_some(commit)
    }
    fn validate(&self) -> Result<()> {
        ensure!(namespace(&self.id), "invalid ID {}", self.id);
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
            github_path(&self.package, true)?;
            ensure!(
                !self.official() || self.official_revision().is_some(),
                "invalid official package URL"
            );
        } else {
            ensure!(
                self.package == format!("packages/{}.json", self.id),
                "use packages/{}.json",
                self.id
            )
        }
        Ok(())
    }
    pub fn fetch_current(&self) -> Result<Vec<u8>> {
        let root = checkout();
        ensure!(
            self.package.starts_with("https://") == root.is_none(),
            "Marketplace source changed. Refresh the catalog."
        );
        self.fetch(root.as_deref().unwrap_or(Path::new("")))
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
        self.verify(&b, &digest(&b))?;
        Ok(b)
    }
    /// Callers compute the digest once, including when using it to locate
    /// the original receipt of an installed package.
    pub(crate) fn verify(&self, b: &[u8], sha256: &str) -> Result<Module> {
        self.validate()?;
        ensure!(b.len() as u64 <= MAX, "package exceeds 16 MiB");
        ensure!(
            sha256 == self.sha256,
            "{} • SHA-256 mismatch. Refresh the catalog",
            self.id
        );
        let m = parse(b, self.official()).context("package invalid")?;
        ensure!(
            m.details() == self.details(),
            "{} • catalog metadata differs from package",
            self.id
        );
        Ok(m)
    }
}
