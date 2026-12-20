use crate::{
    registry::{Listing, Registry, digest},
    *,
};
use anyhow::{Context, Result, ensure};

use semver::{Version, VersionReq};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};

pub fn home() -> PathBuf {
    std::env::var_os("HALL_PASS_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::data_local_dir()
                .unwrap_or_else(std::env::temp_dir)
                .join("Hall Pass")
        })
}
pub fn local() -> PathBuf {
    home().join("Modules")
}
pub fn read(path: &Path) -> Result<Vec<u8>> {
    let m = path.symlink_metadata()?;
    ensure!(
        m.is_file() && !m.is_symlink() && m.len() <= MAX,
        "use a regular file up to 16 MiB"
    );
    let mut data = Vec::with_capacity(m.len() as usize + 1);
    File::open(path)?.take(MAX + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= MAX, "file exceeds size limit");
    Ok(data)
}
pub fn atomic(path: &Path, data: &[u8]) -> Result<()> {
    let dir = path.parent().unwrap();
    fs::create_dir_all(dir)?;
    let mut t = tempfile::NamedTempFile::new_in(dir)?;
    t.write_all(data)?;
    t.as_file().sync_all()?;
    t.persist(path)?;
    Ok(())
}
#[derive(Default)]
pub struct Library {
    pub modules: Vec<Module>,
    pub errors: Vec<String>,
    pub origins: BTreeMap<String, PathBuf>,
}
impl Library {
    pub fn lookup(&self, key: &str) -> Option<(&Module, &Course, &Chapter, &Lesson)> {
        let (id, lesson) = key.split_once('/')?;
        let m = self.modules.iter().find(|m| m.id == id)?;
        for c in &m.courses {
            for h in &c.chapters {
                if let Some(l) = h.lessons.iter().find(|l| l.id == lesson) {
                    return Some((m, c, h, l));
                }
            }
        }
        None
    }
    /// A path is independent. In plan mode the interleaved route is stricter.
    /// Recompute from credits so edits, restored profiles and new units cannot skip gaps.
    pub fn prerequisite(&self, p: &Profile, key: &str, plan: bool) -> Option<(&Module, &Lesson)> {
        let (m, _, _, l) = self.lookup(key)?;
        if plan {
            let mut first = None;
            for (path, step) in study::route(self) {
                if path.id == m.id && step.id == l.id {
                    return first;
                }
                if first.is_none() && !p.done(path, step) {
                    first = Some((path, step));
                }
            }
        }
        m.ordered()
            .take_while(|step| step.id != l.id)
            .find(|step| !p.done(m, step))
            .map(|step| (m, step))
    }

    pub fn next(&self, p: &Profile) -> Option<String> {
        let (active, in_plan) = p.resume_position();
        if in_plan {
            let mut fallback = None;
            let selected = active.split_once('/');
            for (m, l) in study::route(self) {
                if !p.done(m, l) {
                    return Some(m.uid(l));
                }
                if fallback.is_none() || selected == Some((&m.id, &l.id)) {
                    fallback = Some((m, l));
                }
            }
            if let Some((m, l)) = fallback {
                return Some(m.uid(l));
            }
        }
        let current = self.lookup(active);
        let chosen = current.map(|t| t.0);
        #[cfg(target_os = "macos")]
        let chosen = chosen.or_else(|| {
            // Installation order is alphabetical. It is not a curriculum.
            // Honor a previous submission first if a now-missing path was active.
            p.history
                .iter()
                .rev()
                .find_map(|(id, _, _)| self.lookup(id).map(|item| item.0))
                .or_else(|| {
                    [
                        "org.hallpass.general",
                        "org.hallpass.web",
                        "org.hallpass.cs",
                        "org.hallpass.ai",
                    ]
                    .into_iter()
                    .find_map(|id| self.modules.iter().find(|m| m.id == id))
                })
                .or_else(|| self.modules.iter().find(|m| m.difficulty == "Beginner"))
        });
        let m = chosen.or_else(|| self.modules.first())?;
        m.ordered()
            .find(|l| !p.done(m, l))
            .or_else(|| current.map(|t| t.3))
            .or_else(|| m.ordered().next())
            .map(|l| m.uid(l))
    }
    /// Only learner-selected packages enter the runtime library. Loading a
    /// marketplace checkout for author validation must never seed this scan.
    pub fn scan() -> Self {
        Self::collect(None, &local(), Some(&home().join("LastGood")))
    }
    /// Load an explicit set of trusted sources for authoring, audits and tests.
    pub fn load(packages: &Path, installed: &Path) -> Self {
        Self::discover(packages, installed, None)
    }
    pub fn discover(packages: &Path, installed: &Path, cache: Option<&Path>) -> Self {
        Self::collect(Some(packages), installed, cache)
    }
    // A cached version participates only while its original filename is present.
    // Resolve existing dependencies together before activating direct replacements.
    fn collect(packages: Option<&Path>, installed: &Path, cache: Option<&Path>) -> Self {
        let mut index = Self::default();
        let mut candidates = vec![];
        let mut upgrades = BTreeMap::new();
        let mut snapshots = BTreeMap::new();
        let cache = cache.filter(|dir| {
            let safe = Some(*dir) != packages
                && *dir != installed
                && !dir.symlink_metadata().is_ok_and(|m| m.is_symlink())
                && !dir.canonicalize().is_ok_and(|cache| {
                    packages
                        .into_iter()
                        .chain([installed])
                        .any(|d| d.canonicalize().is_ok_and(|source| source == cache))
                });
            if !safe {
                index.errors.push(format!(
                    "Use a separate cache directory • {}",
                    dir.display()
                ))
            }
            safe
        });
        for (dir, trusted) in packages
            .into_iter()
            .map(|dir| (dir, true))
            .chain([(installed, false)])
        {
            let mut paths = vec![];
            match fs::read_dir(dir) {
                Ok(iter) => {
                    for item in iter.flatten() {
                        let path = item.path();
                        if path.extension().is_some_and(|x| x == "json") {
                            paths.push(path)
                        }
                    }
                }
                Err(e) => {
                    if trusted || dir.exists() {
                        index.errors.push(format!("{} • {e}", dir.display()))
                    }
                }
            }
            paths.sort();
            if !trusted
                && let Some(cache) = cache
                && let Ok(files) = fs::read_dir(cache)
            {
                // A deletion ends that file's update history. A later reuse of the name
                // starts fresh. A read error is not evidence that a file was deleted.
                for file in files.flatten() {
                    let path = file.path();
                    if path.extension().is_some_and(|s| s == "json")
                        && installed
                            .join(file.file_name())
                            .symlink_metadata()
                            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
                        && read(&path).and_then(|b| parse(&b, false)).is_ok()
                        && let Err(e) = fs::remove_file(&path)
                    {
                        index
                            .errors
                            .push(format!("Could not forget {} • {e}", path.display()))
                    }
                }
            }
            for path in paths {
                let managed = !trusted && reserved_filename(&path);
                let incoming = read(&path).and_then(|bytes| {
                    if managed {
                        verified_install(installed, &path, &bytes).map(|(module, _)| module)
                    } else if trusted {
                        parse(&bytes, true)
                    } else {
                        imported(installed, &bytes)
                    }
                });
                // The editor's last-good cache is for local edits only. Official
                // packages are installed atomically and must match their receipt.
                if !trusted
                    && !managed
                    && !incoming
                        .as_ref()
                        .is_ok_and(|m| synchronized_community(&m.id).is_some())
                    && let Some(cache) = cache
                {
                    let backup = cache.join(path.file_name().unwrap());
                    snapshots.insert(path.clone(), backup.clone());
                    if let Ok(old) = read(&backup).and_then(|v| imported(installed, &v)) {
                        match incoming {
                            Ok(m) if old.id != m.id => {
                                index.errors.push(format!("{} • module ID changed to {}. Use another filename. Kept {} v{}",path.display(),m.id,old.id,old.version));
                            }
                            Ok(m) => {
                                if serde_json::to_vec(&m).ok() != serde_json::to_vec(&old).ok() {
                                    match compatible(&old, &m) {
                                        Ok(()) => {
                                            upgrades.insert(path.clone(), m);
                                        }
                                        Err(e) => index.errors.push(format!(
                                            "{} • {e:#} • kept v{}",
                                            path.display(),
                                            old.version
                                        )),
                                    }
                                }
                            }
                            Err(e) => {
                                index.errors.push(format!(
                                    "{} • {e:#} • kept v{}",
                                    path.display(),
                                    old.version
                                ));
                            }
                        }
                        candidates.push((old, path));
                        continue;
                    }
                }
                match incoming {
                    Ok(m) => candidates.push((m, path)),
                    Err(e) => index.errors.push(format!("{} • {e:#}", path.display())),
                }
            }
        }
        // Test coordinated replacements against the proposed versions first. An
        // exact dependency pin can move together with the package it requires.
        if !upgrades.is_empty() {
            let mut proposed = Self::default();
            let mut unique = BTreeSet::new();
            for (m, path) in &candidates {
                unique.insert(m.id.as_str());
                proposed
                    .modules
                    .push(upgrades.get(path).unwrap_or(m).clone());
            }
            if unique.len() == candidates.len()
                && proposed
                    .modules
                    .iter()
                    .all(|m| proposed.check_deps(m).is_ok())
            {
                for (m, path) in &mut candidates {
                    if let Some(new) = upgrades.remove(path) {
                        *m = new
                    }
                }
            }
        }
        while !candidates.is_empty() {
            let mut keep = vec![];
            let before = candidates.len();
            for (module, path) in candidates {
                if let Err(error) = index.check_deps(&module) {
                    keep.push((module, path, error));
                    continue;
                }
                if let Some(pos) = index.modules.iter().position(|m| m.id == module.id) {
                    let old = &index.modules[pos];
                    if compatible(old, &module).is_ok() && index.check_dependents(&module).is_ok() {
                        if path != index.origins[&module.id] {
                            index.errors.push(format!(
                                "{} • older copy ignored. Remove the redundant file.",
                                index.origins[&module.id].display()
                            ));
                        }
                        index.origins.insert(module.id.clone(), path);
                        index.modules[pos] = module;
                    } else {
                        index.errors.push(format!("{} • duplicate, older or conflicting version of {}. Keep one compatible file. Using v{}.",path.display(),module.id,old.version))
                    }
                } else {
                    index.origins.insert(module.id.clone(), path);
                    index.modules.push(module)
                }
            }
            // Give every cached dependent a chance to register its version constraint,
            // including files that sort before their dependencies.
            if !upgrades.is_empty() && (keep.is_empty() || keep.len() == before) {
                candidates = keep.into_iter().map(|(m, p, _)| (m, p)).collect();
                candidates.extend(
                    std::mem::take(&mut upgrades)
                        .into_iter()
                        .map(|(path, m)| (m, path)),
                );
                continue;
            }
            if keep.len() == before {
                for (_, path, e) in keep {
                    index.errors.push(format!(
                        "{} • {e} • check for a dependency cycle",
                        path.display()
                    ))
                }
                break;
            }
            candidates = keep.into_iter().map(|(m, p, _)| (m, p)).collect();
        }
        for m in &index.modules {
            if let Some(path) = snapshots.get(&index.origins[&m.id])
                && let Ok(bytes) = serde_json::to_vec(m)
                && bytes.len() as u64 <= MAX
                && read(path).ok().as_ref() != Some(&bytes)
                && let Err(e) = atomic(path, &bytes)
            {
                index
                    .errors
                    .push(format!("Could not back up {} • {e}", m.id))
            }
        }
        index
    }
    fn check_deps(&self, m: &Module) -> Result<()> {
        for (id, req) in &m.dependencies {
            let d = self
                .modules
                .iter()
                .find(|d| d.id == *id)
                .with_context(|| format!("install dependency {id} {req} first"))?;
            ensure!(
                VersionReq::parse(req)?.matches(&Version::parse(&d.version)?),
                "dependency {id} needs {req}. Found {}",
                d.version
            )
        }
        let mut seen = BTreeSet::new();
        let mut pending = m.dependencies.keys().collect::<Vec<_>>();
        while let Some(id) = pending.pop() {
            ensure!(
                id != &m.id,
                "dependency cycle involving {id}. Remove the circular dependency"
            );
            if seen.insert(id)
                && let Some(dep) = self.modules.iter().find(|d| d.id == *id)
            {
                pending.extend(dep.dependencies.keys())
            }
        }
        Ok(())
    }
    fn check_dependents(&self, m: &Module) -> Result<()> {
        for parent in &self.modules {
            if let Some(req) = parent.dependencies.get(&m.id) {
                ensure!(
                    VersionReq::parse(req)?.matches(&Version::parse(&m.version)?),
                    "{} requires {} {req}",
                    parent.id,
                    m.id
                )
            }
        }
        Ok(())
    }
    pub fn install(&self, dir: &Path, data: &[u8]) -> Result<String> {
        self.write_package(dir, data, imported(dir, data)?, None)
    }

    /// A user-supplied JSON file can never claim the official publisher. Even
    /// a valid download must still match the active catalog at commit time.
    pub fn install_listing(&self, dir: &Path, listing: &Listing, data: &[u8]) -> Result<String> {
        ensure!(
            Registry::cached().entries.contains(listing),
            "Marketplace listing changed. Refresh and try again."
        );
        let module = listing.verify(data, &digest(data))?;
        if !listing.is_marketplace_source() {
            ensure!(
                synchronized_community(&module.id).is_none_or(|hash| hash == listing.sha256),
                "Synced path ID. Use Marketplace or give your fork its own ID."
            );
        }
        self.write_package(
            dir,
            data,
            module,
            listing.is_marketplace_source().then_some(listing),
        )
    }

    fn write_package(
        &self,
        dir: &Path,
        data: &[u8],
        m: Module,
        receipt: Option<&Listing>,
    ) -> Result<String> {
        self.check_deps(&m)?;
        self.check_dependents(&m)?;
        let mut file = dir.join(format!("{}.json", m.id));
        if let Some(old) = self.modules.iter().find(|o| o.id == m.id) {
            compatible(old, &m)?;
            file = self
                .origins
                .get(&m.id)
                .context("missing package path")?
                .clone();
            ensure!(
                file.parent() == Some(dir),
                "cannot replace an authoring source"
            );
        } else {
            ensure!(
                !file.exists(),
                "a file named {} already exists. Inspect it first",
                file.display()
            )
        }
        if let Some(listing) = receipt {
            // Persist the immutable digest receipt first. A failed update leaves
            // the prior file and its own receipt valid, even without a network.
            atomic(
                &receipt_path(dir, &listing.sha256)?,
                &serde_json::to_vec(listing)?,
            )?;
        }
        atomic(&file, data)?;
        Ok(format!("Installed {} v{}", m.title, m.version))
    }

    pub fn remove(&self, dir: &Path, id: &str) -> Result<()> {
        let path = self.origins.get(id).context("module not installed")?;
        ensure!(
            path.parent() == Some(dir),
            "cannot remove an authoring source"
        );
        for parent in &self.modules {
            ensure!(
                !parent.dependencies.contains_key(id),
                "{} requires {id}",
                parent.title
            );
        }
        // Delete only reproducible, unmodified official packages. A learner's
        // editable imports and local projects remain recoverable in Removed/.
        if reserved_filename(path) {
            let (module, receipt) = verified_install(dir, path, &read(path)?)?;
            ensure!(
                self.modules
                    .iter()
                    .any(|m| m.id == id && module.details() == m.details()),
                "package changed. Refresh before removing it"
            );
            fs::remove_file(path)?;
            fs::remove_file(receipt)?;
            return Ok(());
        }
        let removed = dir
            .parent()
            .context("missing application directory")?
            .join("Removed");
        fs::create_dir_all(&removed)?;
        fs::rename(
            path,
            removed.join(format!(
                "{id}-{}.json",
                chrono::Local::now().timestamp_micros()
            )),
        )?;
        Ok(())
    }
}

// Personal imports must not reuse public Cloud credits and draft keys. A
// published community update can be newer than the build, even offline.
fn synchronized_community(id: &str) -> Option<&'static str> {
    #[derive(serde::Deserialize)]
    struct Pin {
        community: BTreeMap<String, String>,
    }
    static PIN: std::sync::LazyLock<Pin> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("../marketplace.lock"))
            .expect("verified marketplace.lock")
    });
    PIN.community.get(id).map(String::as_str)
}

fn imported(dir: &Path, data: &[u8]) -> Result<Module> {
    let module = parse(data, false)?;
    if let Some(expected) = synchronized_community(&module.id) {
        let hash = digest(data);
        // The last bundled client installed this exact published file before
        // Marketplace receipts existed. Keep its normal update path available.
        let published_before_receipts = module.id == "edu.fieldnotes"
            && hash == "815251589ca0aaf7b7da7d5ccf868e287b93750b323e637e19d5837349778247";
        if hash != expected && !published_before_receipts {
            let receipt = receipt_path(dir, &hash)?;
            let listing: Listing = decode(&read(&receipt).context(
                "Synced path ID. Install through Marketplace or give your fork its own ID.",
            )?)?;
            ensure!(
                listing.is_marketplace_source()
                    && listing.sha256 == hash
                    && listing.details() == module.details(),
                "Synced package does not match its Marketplace receipt"
            );
        }
    }
    Ok(module)
}

fn reserved_filename(path: &Path) -> bool {
    path.file_stem()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("org.hallpass."))
}

// Separate authenticated provenance from the watched import folder. A listing
// refresh may change versions or delist a package without invalidating a
// learner's earlier, explicitly installed copy.
fn receipt_path(dir: &Path, hash: &str) -> Result<PathBuf> {
    let root = dir
        .parent()
        .context("missing application directory")?
        .join("MarketplaceReceipts");
    ensure!(
        !root.is_symlink(),
        "use a regular marketplace receipt directory"
    );
    Ok(root.join(format!("{hash}.json")))
}

fn verified_install(dir: &Path, file: &Path, data: &[u8]) -> Result<(Module, PathBuf)> {
    let hash = digest(data);
    let path = receipt_path(dir, &hash)?;
    let listing: Listing = decode(
        &read(&path)
            .context("official package missing its receipt. Install through Marketplace")?,
    )?;
    ensure!(
        listing.official() && file.file_stem().and_then(|name| name.to_str()) == Some(&listing.id),
        "official package filename does not match its receipt"
    );
    Ok((listing.verify(data, &hash)?, path))
}

fn compatible(old: &Module, m: &Module) -> Result<()> {
    let a = &old.version;
    ensure!(
        marketplace::can_upgrade(a, &m.version),
        "{} v{} installed. Use a newer compatible version or a new module ID",
        old.id,
        a
    );
    let lessons = m
        .path()
        .into_iter()
        .map(|l| (&l.id, &l.exercise))
        .collect::<BTreeMap<_, _>>();
    for l in old.path() {
        ensure!(
            lessons.get(&l.id).is_some_and(|e| e.id == l.exercise.id
                && e.kind == l.exercise.kind
                && e.xp == l.exercise.xp),
            "update breaks lesson {}. Preserve IDs, exercise kinds and XP",
            l.id
        )
    }
    for c in &old.courses {
        ensure!(
            m.courses
                .iter()
                .any(|v| v.id == c.id && v.project == c.project),
            "preserve course or project {}",
            c.id
        );
        for h in &c.chapters {
            ensure!(
                m.courses
                    .iter()
                    .flat_map(|v| &v.chapters)
                    .any(|v| v.id == h.id),
                "preserve chapter {}",
                h.id
            )
        }
    }
    Ok(())
}
pub fn stamp(dir: &Path) -> Vec<(PathBuf, u64, Option<std::time::SystemTime>)> {
    let mut files = vec![];
    if let Ok(iter) = fs::read_dir(dir) {
        for f in iter.flatten() {
            if f.path().extension().is_some_and(|v| v == "json")
                && let Ok(m) = f.metadata()
            {
                files.push((f.path(), m.len(), m.modified().ok()))
            }
        }
    }
    files.sort();
    files
}
