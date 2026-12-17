use crate::*;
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
        let m = current.map(|t| t.0).or_else(|| self.modules.first())?;
        m.ordered()
            .find(|l| !p.done(m, l))
            .or_else(|| current.map(|t| t.3))
            .or_else(|| m.ordered().next())
            .map(|l| m.uid(l))
    }
    pub fn scan() -> Self {
        Self::discover(
            &resources().join("modules"),
            &local(),
            Some(&home().join("LastGood")),
        )
    }
    pub fn load(bundled: &Path, installed: &Path) -> Self {
        Self::discover(bundled, installed, None)
    }
    // A cached version participates only while its original filename is present.
    // Resolve existing dependencies together before activating direct replacements.
    pub fn discover(bundled: &Path, installed: &Path, cache: Option<&Path>) -> Self {
        let mut index = Self::default();
        let mut candidates = vec![];
        let mut upgrades = BTreeMap::new();
        let mut snapshots = BTreeMap::new();
        let cache = cache.filter(|dir| {
            let safe = *dir != bundled
                && *dir != installed
                && !dir.symlink_metadata().is_ok_and(|m| m.is_symlink())
                && !dir.canonicalize().is_ok_and(|cache| {
                    [bundled, installed]
                        .iter()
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
        for (dir, official) in [(bundled, true), (installed, false)] {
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
                    if official || dir.exists() {
                        index.errors.push(format!("{} • {e}", dir.display()))
                    }
                }
            }
            paths.sort();
            if !official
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
                let incoming = read(&path).and_then(|v| parse(&v, official));
                if !official && let Some(cache) = cache {
                    let backup = cache.join(path.file_name().unwrap());
                    snapshots.insert(path.clone(), backup.clone());
                    if let Ok(old) = read(&backup).and_then(|v| parse(&v, false)) {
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
        let m = parse(data, false)?;
        self.check_deps(&m)?;
        self.check_dependents(&m)?;
        let mut file = dir.join(format!("{}.json", m.id));
        if let Some(old) = self.modules.iter().find(|o| o.id == m.id) {
            compatible(old, &m)?;
            file = self.origins[&m.id].clone();
            ensure!(file.parent() == Some(dir), "built-in module is protected");
        } else {
            ensure!(
                !file.exists(),
                "a file named {} already exists. Inspect it first",
                file.display()
            )
        }
        atomic(&file, data)?;
        Ok(format!("Installed {} v{}", m.title, m.version))
    }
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
            lessons
                .get(&l.id)
                .is_some_and(|e| e.id == l.exercise.id && e.kind == l.exercise.kind),
            "update breaks lesson {}. Preserve IDs and exercise kinds",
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
