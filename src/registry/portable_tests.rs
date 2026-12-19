use super::*;

const CATALOG: &[u8] = include_bytes!("../../marketplace/catalog.json");

fn snapshot() -> (tempfile::TempDir, Registry) {
    let folder = tempfile::tempdir().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace");
    let local = Registry::parse_manifest(CATALOG).unwrap();
    std::fs::write(folder.path().join("catalog.json"), CATALOG).unwrap();
    std::fs::create_dir(folder.path().join("packages")).unwrap();
    for entry in &local.entries {
        std::fs::copy(
            root.join(&entry.package),
            folder.path().join(&entry.package),
        )
        .unwrap();
    }
    (folder, local)
}

fn remote_catalog(local: &Registry) -> Registry {
    let lock: serde_json::Value =
        serde_json::from_str(include_str!("../../marketplace.lock")).unwrap();
    let revision = lock["revision"].as_str().unwrap();
    let mut registry = local.clone();
    for entry in &mut registry.entries {
        entry.package = format!("{OFFICIAL_PACKAGES}{revision}/{}", entry.package);
    }
    Registry::load_for(
        &serde_json::to_vec(&registry).unwrap(),
        Some(DEFAULT_CATALOG),
    )
    .unwrap()
}

fn assert_registry(actual: Registry, expected: &Registry) {
    assert_eq!(actual.format, expected.format);
    assert_eq!(actual.entries, expected.entries);
}

#[test]
fn portable_locked_snapshot_supplies_missing_official_cache() {
    let (folder, local) = snapshot();
    assert_registry(
        Registry::default().with_snapshot(Some(DEFAULT_CATALOG), Some(folder.path())),
        &local,
    );
    let remote = remote_catalog(&local);
    assert_registry(
        remote.with_snapshot(Some(DEFAULT_CATALOG), Some(folder.path())),
        &local,
    );
}

#[test]
fn portable_current_remote_catalog_remains_authoritative() {
    let (folder, local) = snapshot();
    let mut remote = remote_catalog(&local);
    assert!(remote.entries.len() >= 5);
    remote.entries[0].sha256 = "a".repeat(64);
    remote.entries[1].version = "999.0.0".to_owned();
    remote.entries[2].title.push_str(" (revised)");
    remote.entries[3].minutes += 1;
    let mut additional = remote.entries[4].clone();
    additional.id = "org.hallpass.new-course".to_owned();
    let (prefix, _) = additional.package.split_once("packages/").unwrap();
    additional.package = format!("{prefix}packages/{}.json", additional.id);
    remote.entries.push(additional);
    let removed_id = remote.entries.remove(5).id;
    let mut expected = remote.clone();
    for entry in &mut expected.entries {
        if let Some(original) = local
            .entries
            .iter()
            .find(|original| original.id == entry.id)
        {
            let mut candidate = entry.clone();
            candidate.package.clone_from(&original.package);
            if candidate == *original {
                *entry = candidate;
            }
        }
    }
    let result = remote.with_snapshot(Some(DEFAULT_CATALOG), Some(folder.path()));
    assert!(!result.entries.iter().any(|entry| entry.id == removed_id));
    assert_registry(result, &expected);
}

#[test]
fn portable_does_not_override_an_empty_remote_or_another_source() {
    let (folder, local) = snapshot();
    let empty = Registry {
        format: 1,
        entries: vec![],
    };
    assert_registry(
        empty
            .clone()
            .with_snapshot(Some(DEFAULT_CATALOG), Some(folder.path())),
        &empty,
    );
    let custom = Some("https://raw.githubusercontent.com/example/catalog/main/catalog.json");
    for source in [None, custom] {
        assert_registry(
            Registry::default().with_snapshot(source, Some(folder.path())),
            &Registry::default(),
        );
        assert_registry(
            local.clone().with_snapshot(source, Some(folder.path())),
            &local,
        );
    }
}

#[test]
fn portable_does_not_substitute_a_missing_package_or_unofficial_url() {
    let (folder, local) = snapshot();
    let mut remote = remote_catalog(&local);
    std::fs::remove_file(folder.path().join(&local.entries[0].package)).unwrap();
    remote.entries[1].package = format!(
        "https://raw.githubusercontent.com/example/catalog/{}/{}",
        "a".repeat(40),
        local.entries[1].package
    );
    let mut expected = local.clone();
    expected.entries[0] = remote.entries[0].clone();
    expected.entries[1] = remote.entries[1].clone();
    assert_registry(
        remote.with_snapshot(Some(DEFAULT_CATALOG), Some(folder.path())),
        &expected,
    );
}

#[test]
fn portable_requires_the_locked_regular_manifest() {
    let (folder, local) = snapshot();
    let remote = remote_catalog(&local);
    let manifest = folder.path().join("catalog.json");
    // A valid manifest with a different digest is stale, even if it only has
    // a harmless formatting change.
    let mut altered = CATALOG.to_vec();
    altered.push(b'\n');
    std::fs::write(&manifest, altered).unwrap();
    let check = |folder: Option<&Path>| {
        assert_registry(
            Registry::default().with_snapshot(Some(DEFAULT_CATALOG), folder),
            &Registry::default(),
        );
        assert_registry(
            remote.clone().with_snapshot(Some(DEFAULT_CATALOG), folder),
            &remote,
        );
    };
    check(Some(folder.path()));
    std::fs::write(&manifest, b"invalid JSON").unwrap();
    check(Some(folder.path()));
    std::fs::remove_file(&manifest).unwrap();
    check(Some(folder.path()));
    check(None);

    #[cfg(unix)]
    {
        let original = folder.path().join("original-catalog.json");
        std::fs::write(&original, CATALOG).unwrap();
        std::os::unix::fs::symlink(&original, &manifest).unwrap();
        check(Some(folder.path()));
    }
}
