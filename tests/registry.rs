//! Trusted registry boundaries tested with no external requests.
use anyhow::Result;
use hall_pass::registry::{DEFAULT_CATALOG, Registry, digest};
use serde_json::{json, to_vec};
use std::{fs, path::Path};
use tempfile::tempdir;

const LOCAL: &[u8] = include_bytes!("../marketplace/catalog.json");
const PACKAGE: &[u8] = include_bytes!("../marketplace/packages/edu.fieldnotes.json");
const SOURCE: &str = "https://raw.githubusercontent.com/school/lessons/main/catalog.github.json";
const SHA: &str = "ab3737aa1d293b78ab516fe963c57c465c9890fa";

fn pinned() -> Result<Registry> {
    let mut registry = Registry::parse_manifest(LOCAL)?;
    registry.entries.retain(|e| e.id == "edu.fieldnotes");
    registry.entries[0].package = format!(
        "https://raw.githubusercontent.com/school/lessons/{SHA}/packages/edu.fieldnotes.json"
    );
    Ok(registry)
}

#[test]
fn rejects_noncanonical_urls_before_fetching() -> Result<()> {
    let mut r = pinned()?;
    let good = r.entries[0].package.clone();
    for bad in [
        good.replace("https://", "http://"),
        good.replace("https://", "https://user@"),
        good.replace(".com/", ".com:443/"),
        good.replace(".com/", ".com.example/"),
        good.replace("/school/", "//"),
        good.replace("/school/", "/../"),
        good.replace("/lessons/", "/%2e%2e/"),
        good.replace("/packages/", r"\packages\"),
        good.replace("/packages/", "/bad/../packages/"),
        good.replace(SHA, "main"),
        good.replace(SHA, &"z".repeat(40)),
        good.replace(".json", ".json?ref=main"),
        good.replace(".json", ".json#x"),
        format!("https://raw.githubusercontent.com/school/lessons/{SHA}"),
    ] {
        r.entries[0].package = bad.clone();
        assert!(Registry::parse_manifest(&to_vec(&r)?).is_err(), "{bad}");
        assert!(
            r.entries[0]
                .fetch_with(Path::new("."), |_| panic!("unexpected request"))
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn validates_metadata_before_caching_and_after_download() -> Result<()> {
    let r = pinned()?;
    for (field, value) in [
        ("minutes", json!(0)),
        ("difficulty", json!("Expert")),
        ("license", json!("  ")),
        ("author", json!("")),
        ("category", json!("\n")),
        ("title", json!("")),
        ("description", json!("")),
        ("sha256", json!("A".repeat(64))),
        ("id", json!("org.hallpass.fake")),
    ] {
        let mut v = json!(r);
        v["entries"][0][field] = value;
        assert!(Registry::parse_manifest(&to_vec(&v)?).is_err(), "{field}");
    }
    let root = Path::new(".");
    let mut e = r.entries[0].clone();
    assert_eq!(
        e.fetch_with(root, |url| {
            assert_eq!(url, e.package);
            Ok(PACKAGE.to_vec())
        })?,
        PACKAGE
    );
    assert!(e.fetch_with(root, |_| Ok(b"changed".to_vec())).is_err());
    e.tags.push("different".to_owned());
    assert!(e.fetch_with(root, |_| Ok(PACKAGE.to_vec())).is_err());
    Ok(())
}

#[test]
fn offline_reopen_never_replaces_a_good_cache_or_falls_back_to_another_source() -> Result<()> {
    let tmp = tempdir()?;
    let cache = tmp.path().join("cache/catalog.json");
    let checkout = tmp.path();
    let manifest = checkout.join("catalog.json");
    fs::write(&manifest, LOCAL)?;
    let bytes = to_vec(&pinned()?)?;
    Registry::sync_with(Some(SOURCE), &cache, &manifest, |url| {
        assert_eq!(url, SOURCE);
        Ok(bytes.clone())
    })?;
    assert!(
        Registry::sync_with(
            Some("https://example.com/catalog.json"),
            &cache,
            &manifest,
            |_| panic!("unexpected request")
        )
        .is_err()
    );
    assert!(
        Registry::sync_with(Some(SOURCE), &cache, &manifest, |_| anyhow::bail!(
            "offline"
        ))
        .is_err()
    );
    assert!(Registry::sync_with(Some(SOURCE), &cache, &manifest, |_| Ok(LOCAL.to_vec())).is_err());
    assert_eq!(fs::read(&cache)?, bytes);
    assert_eq!(
        to_vec(&Registry::cached_from(&cache, Some(SOURCE), Some(checkout)))?,
        bytes
    );
    let local = to_vec(&Registry::parse_manifest(LOCAL)?)?;
    assert_eq!(
        to_vec(&Registry::cached_from(&cache, None, Some(checkout)))?,
        local
    );
    fs::write(&cache, b"truncated")?;
    assert!(
        Registry::cached_from(&cache, Some(SOURCE), Some(checkout))
            .entries
            .is_empty()
    );
    Registry::sync_with(None, &cache, &manifest, |_| {
        panic!("offline refresh requested network")
    })?;
    assert_eq!(fs::read(&cache)?, LOCAL);
    Ok(())
}
#[test]
fn browse_joins_local_and_available_and_only_offers_compatible_updates() -> Result<()> {
    use hall_pass::{
        Library,
        marketplace::{Search, browse},
        parse,
    };
    let mut catalog = pinned()?;
    let mut lib = Library::default();
    let filter = |filter| Search {
        filter,
        ..Default::default()
    };
    assert_eq!(browse(&catalog, &lib, filter("Available")).len(), 1);
    let mut fixture = parse(PACKAGE, false)?;
    fixture.version = "1.0.0".into();
    catalog.entries[0].version.clone_from(&fixture.version);
    lib.modules.push(fixture);
    assert!(browse(&catalog, &lib, filter("Available")).is_empty());
    let criteria = Search {
        text: "fIeLD",
        category: "Data Science",
        difficulty: "Beginner",
        filter: "Installed",
    };
    assert_eq!(browse(&catalog, &lib, criteria).len(), 1);
    assert!(browse(&catalog, &lib, filter("Official")).is_empty());
    for (version, expected) in [
        ("1.1.0", 1),
        ("2.0.0", 0),
        ("1.0.0+rebuild", 0),
        ("0.9.0", 0),
    ] {
        catalog.entries[0].version = version.to_owned();
        assert_eq!(browse(&catalog, &lib, filter("Updates")).len(), expected);
    }
    catalog.entries.clear();
    let rows = browse(&catalog, &lib, filter("Community"));
    assert_eq!(rows.len(), 1);
    assert!(rows[0].listing.is_none());
    assert_eq!(rows[0].info.version, "1.0.0");
    Ok(())
}

#[test]
fn official_namespace_requires_the_published_catalog_and_a_single_package_revision() -> Result<()> {
    let mut catalog = Registry::parse_manifest(LOCAL)?;
    let tmp = tempdir()?;
    let cache = tmp.path().join("catalog.json");
    let publish = |source: &str, c: &Registry| {
        Registry::sync_with(Some(source), &cache, Path::new(""), |_| Ok(to_vec(c)?))
    };
    for e in &mut catalog.entries {
        e.package = format!(
            "https://raw.githubusercontent.com/SYMBaiEX/hall-pass-marketplace/{SHA}/{}",
            e.package
        );
    }
    assert!(catalog.entries.iter().any(|entry| entry.official()));
    publish(DEFAULT_CATALOG, &catalog)?;
    let expected = fs::read(&cache)?;
    assert!(publish(SOURCE, &catalog).is_err());
    let first = catalog.entries[0].package.clone();
    for bad in [
        first.replace(SHA, &"1".repeat(40)),
        first.replace("/packages/", "/other/"),
        first.replace("/SYMBaiEX/", "/school/"),
    ] {
        catalog.entries[0].package = bad;
        assert!(publish(DEFAULT_CATALOG, &catalog).is_err());
    }
    assert_eq!(fs::read(&cache)?, expected);
    Ok(())
}

fn cli(home: &Path, checkout: Option<&Path>, args: &[&str], succeeds: bool) -> Result<String> {
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_hall-pass"));
    cmd.env("HALL_PASS_HOME", home)
        .env("HALL_PASS_OFFLINE", "1")
        .env_remove("HALL_PASS_MARKETPLACE_DIR")
        .env_remove("HALL_PASS_REGISTRY")
        .args(args);
    if let Some(root) = checkout {
        cmd.env("HALL_PASS_MARKETPLACE_DIR", root);
    }
    let output = cmd.output()?;
    assert_eq!(
        output.status.success(),
        succeeds,
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout)?)
}

#[test]
fn fresh_install_is_empty_and_browsing_writes_no_lessons() -> Result<()> {
    let home = tempdir()?;
    let dir = home.path();
    let catalog = Registry::parse_manifest(LOCAL)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace");
    let checkout = Some(root.as_path());
    assert!(cli(dir, None, &["list"], true)?.is_empty());
    assert!(cli(dir, None, &["marketplace", "list"], true)?.is_empty());
    let results = cli(dir, checkout, &["marketplace", "list"], true)?;
    for e in &catalog.entries {
        assert!(results.contains(&e.id));
    }
    assert!(!dir.join("Modules").exists());
    assert!(cli(dir, checkout, &["list"], true)?.is_empty());
    let id = "org.hallpass.ai";
    let source = root.join(format!("packages/{id}.json"));
    // Neither file imports nor unverified drops can claim the publisher namespace.
    cli(dir, checkout, &["install", source.to_str().unwrap()], false)?;
    fs::create_dir_all(dir.join("Modules"))?;
    let path = dir.join(format!("Modules/{id}.json"));
    fs::copy(&source, &path)?;
    assert!(cli(dir, checkout, &["list"], true)?.is_empty());
    fs::remove_file(&path)?;

    cli(dir, checkout, &["marketplace", "install", id], true)?;
    let bytes = fs::read(&path)?;
    assert_eq!(bytes, fs::read(&source)?);
    assert_eq!(fs::read_dir(dir.join("Modules"))?.count(), 1);
    // An installed official course must survive going offline, losing the
    // developer link and losing the listing cache.
    fs::remove_dir_all(dir.join("registry"))?;
    let installed = cli(dir, None, &["list"], true)?;
    assert_eq!(installed.lines().count(), 1);
    assert!(installed.starts_with(id));
    fs::write(&path, [bytes.as_slice(), b"\n"].concat())?;
    assert!(cli(dir, None, &["list"], true)?.is_empty());
    fs::write(&path, &bytes)?;

    let receipt = dir
        .join("MarketplaceReceipts")
        .join(format!("{}.json", digest(&bytes)));
    let original = fs::read(&receipt)?;
    let mut tampered: serde_json::Value = serde_json::from_slice(&original)?;
    tampered["author"] = json!("Changed");
    fs::write(&receipt, to_vec(&tampered)?)?;
    assert!(cli(dir, None, &["list"], true)?.is_empty());
    fs::write(&receipt, original)?;

    let module = hall_pass::parse(&bytes, true)?;
    let first = module.ordered().next().unwrap();
    let file = dir.join("progress.json");
    let mut profile = hall_pass::Profile::default();
    profile.submit(&module, first, true, hall_pass::today());
    profile.bookmarks.insert(module.uid(first));
    profile.save(&file)?;
    cli(dir, None, &["marketplace", "remove", id], true)?;
    assert!(cli(dir, None, &["list"], true)?.is_empty());
    assert!(!path.exists() && !receipt.exists() && !dir.join("Removed").exists());
    cli(dir, checkout, &["marketplace", "install", id], true)?;
    assert_eq!(cli(dir, None, &["list"], true)?, installed);
    let restored = hall_pass::Profile::load(&file)?;
    assert!(restored.done(&module, first));
    assert!(restored.bookmarks.contains(&module.uid(first)));

    // Community packages may contain unpublished local edits.
    cli(
        dir,
        checkout,
        &["marketplace", "install", "edu.fieldnotes"],
        true,
    )?;
    cli(
        dir,
        None,
        &["marketplace", "remove", "edu.fieldnotes"],
        true,
    )?;
    let removed = fs::read_dir(dir.join("Removed"))?.next().unwrap()?.path();
    assert_eq!(fs::read(removed)?, PACKAGE);
    assert_eq!(cli(dir, None, &["list"], true)?, installed);
    Ok(())
}

#[test]
fn checked_official_update_is_opt_in_and_preserves_previous_install_on_failure() -> Result<()> {
    let tmp = tempdir()?;
    let dir = tmp.path();
    let checkout = dir.join("checkout");
    fs::create_dir_all(checkout.join("packages"))?;
    let mut catalog = Registry::parse_manifest(LOCAL)?;
    catalog.entries.retain(|e| e.id == "edu.fieldnotes");
    let package: serde_json::Value = serde_json::from_slice(PACKAGE)?;
    let id = "org.hallpass.example";
    let apply = |version: &str, broken: bool| -> Result<()> {
        let mut package = package.clone();
        let mut catalog = catalog.clone();
        package["id"] = json!(id);
        package["version"] = json!(version);
        let bytes = to_vec(&package)?;
        let listing = &mut catalog.entries[0];
        listing.id = id.into();
        listing.version = version.into();
        listing.package = format!("packages/{id}.json");
        listing.sha256 = digest(&bytes);
        fs::write(
            checkout.join(&listing.package),
            if broken {
                b"bad".as_slice()
            } else {
                bytes.as_slice()
            },
        )?;
        fs::write(checkout.join("catalog.json"), to_vec(&catalog)?)?;
        Ok(())
    };
    let run = |args: &[&str], expected| cli(dir, Some(&checkout), args, expected);
    let install = &["marketplace", "install", id];
    apply("1.0.0", false)?;
    run(install, true)?;
    apply("1.0.1", true)?;
    run(install, false)?;
    assert!(run(&["list"], true)?.contains("v1.0.0"));
    apply("1.0.1", false)?;
    assert!(run(&["marketplace", "list"], true)?.contains("v1.0.1"));
    assert!(run(&["list"], true)?.contains("v1.0.0"));
    run(install, true)?;
    assert!(run(&["list"], true)?.contains("v1.0.1"));
    apply("2.0.0", false)?;
    run(install, false)?;
    assert!(run(&["list"], true)?.contains("v1.0.1"));
    Ok(())
}

#[test]
#[cfg(feature = "desktop")]
fn one_mac_shares_installed_packages_but_keeps_cloud_profiles_and_queues_separate() -> Result<()> {
    use hall_pass::{
        Profile,
        cloud::{bridge, store},
    };
    let home = tempdir()?;
    let dir = home.path();
    let cloud = dir.join("cloud");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace");
    let id = "org.hallpass.general";
    let install = || cli(dir, Some(&root), &["marketplace", "install", id], true);
    install()?;
    let file = dir.join(format!("Modules/{id}.json"));
    let path = hall_pass::parse(&fs::read(&file)?, true)?;
    let lesson = path.ordered().next().unwrap();
    let alice = "a".repeat(64);
    let bob = "b".repeat(64);
    let mut a = Profile::default();
    let mut b = Profile::default();
    a.submit(&path, lesson, true, hall_pass::today());
    b.set_draft(&path, lesson, "an unsynced answer".into());
    for (actor, profile) in [(&alice, &a), (&bob, &b)] {
        let ops = bridge::diff(&Profile::default(), profile);
        assert!(!ops.is_empty());
        store::save(&cloud, actor, profile, &ops)?;
    }
    let before = [
        store::pending(&cloud, &alice)?,
        store::pending(&cloud, &bob)?,
    ];
    cli(dir, None, &["marketplace", "remove", id], true)?;
    install()?;
    let path = hall_pass::parse(&fs::read(&file)?, true)?;
    let lesson = path.ordered().next().unwrap();
    let a = store::load(&cloud, &alice)?.unwrap();
    let b = store::load(&cloud, &bob)?.unwrap();
    assert!(a.done(&path, lesson) && !b.done(&path, lesson));
    assert!(!a.drafts.contains_key(&path.credit(lesson)));
    assert_eq!(b.drafts[&path.credit(lesson)], "an unsynced answer");
    assert_eq!(
        before,
        [
            store::pending(&cloud, &alice)?,
            store::pending(&cloud, &bob)?
        ]
    );
    Ok(())
}

#[test]
fn dashboard_plan_and_companion_never_resume_an_uninstalled_lesson() -> Result<()> {
    use hall_pass::{Library, Module, Profile, learning, study, today};

    fn check_subsets(rest: &mut Vec<Module>, installed: &mut Library, profile: &mut Profile) {
        // Move modules instead of cloning their lessons and media for each subset.
        if let Some(module) = rest.pop() {
            check_subsets(rest, installed, profile);
            installed.modules.push(module);
            check_subsets(rest, installed, profile);
            rest.push(installed.modules.pop().unwrap());
            return;
        }
        let empty = installed.modules.is_empty();
        for plan in [false, true] {
            profile.in_plan = plan;
            let next = installed.next(profile);
            assert_eq!(next.is_none(), empty);
            if let Some(key) = next {
                assert!(installed.lookup(&key).is_some());
                assert!(installed.prerequisite(profile, &key, plan).is_none());
            }
            let guide = learning::recommended_lesson(installed, profile, today());
            assert_eq!(guide.is_none(), empty);
            if let Some((key, _)) = guide {
                assert!(installed.lookup(&key).is_some());
            }
        }
        let available = study::installed_stages(installed).count();
        assert_eq!(available == 0, study::route(installed).next().is_none());
    }

    let empty = tempdir()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace/packages");
    let mut all = Library::load(&root, empty.path());
    assert!(all.errors.is_empty(), "{:?}", all.errors);
    // Exercise all 512 combinations of the initial nine listings, bounding
    // test work as contributors add more packages.
    all.modules.truncate(9);
    let mut profile = Profile::default();
    for module in &all.modules {
        let first = module.ordered().next().unwrap();
        profile.completed.insert(module.credit(first), today());
        profile.active = module.uid(first);
    }
    check_subsets(&mut all.modules, &mut Library::default(), &mut profile);
    Ok(())
}

#[test]
fn private_forks_cannot_use_public_cloud_keys_even_through_the_watched_folder() -> Result<()> {
    let tmp = tempdir()?;
    let installed = tmp.path().join("Modules");
    let cache = tmp.path().join("LastGood");
    let empty = tmp.path().join("empty");
    for dir in [&installed, &cache, &empty] {
        fs::create_dir(dir)?;
    }
    let scan = || hall_pass::Library::discover(&empty, &installed, Some(&cache));
    let mut fork: serde_json::Value = serde_json::from_slice(PACKAGE)?;
    fork["title"] = json!("Private study notes");
    let bytes = to_vec(&fork)?;
    assert!(scan().install(&installed, &bytes).is_err());
    fs::write(installed.join("local.json"), &bytes)?;
    fs::write(cache.join("local.json"), &bytes)?;
    let rejected = scan();
    assert!(rejected.modules.is_empty());
    assert!(rejected.errors.iter().any(|e| e.contains("Synced path ID")));
    fork["id"] = json!("study.private");
    fs::write(installed.join("local.json"), to_vec(&fork)?)?;
    assert_eq!(scan().modules[0].id, "study.private");
    scan().install(&installed, PACKAGE)?;
    assert_eq!(scan().modules.len(), 2);
    Ok(())
}

#[test]
fn marketplace_prioritizes_subject_shortcuts_without_changing_listing_identity() -> Result<()> {
    use hall_pass::{
        Library,
        marketplace::{Search, browse},
    };
    let catalog = Registry::parse_manifest(LOCAL)?;
    let library = Library::default();
    let find = |text: &str| {
        browse(
            &catalog,
            &library,
            Search {
                text,
                ..Default::default()
            },
        )
    };
    for (query, expected) in [
        (" AI ", "org.hallpass.ai"),
        ("Artificial  INTELLIGENCE", "org.hallpass.ai"),
        ("Cs", "org.hallpass.cs"),
        ("Web", "org.hallpass.web"),
        ("math", "org.hallpass.general"),
        ("logic", "org.hallpass.cs"),
        ("coding", "org.hallpass.web"),
    ] {
        let rows = find(query);
        assert_eq!(rows[0].info.id, expected, "{query}");
        for item in rows {
            assert_eq!(catalog.entries[item.listing.unwrap()].id, item.info.id);
        }
    }
    assert!(
        find("AI  storm")
            .iter()
            .any(|i| i.info.id == "org.hallpass.ai")
    );
    assert!(find("AI rain gauge").is_empty());
    let ai = find("ai");
    assert!(ai.iter().any(|i| i.info.id == "org.hallpass.vibe-coding"));
    assert!(!ai.iter().any(|i| i.info.id == "edu.fieldnotes")); // rain
    assert!(!ai.iter().any(|i| i.info.id == "org.hallpass.chain"));
    assert!(find("rain").iter().any(|i| i.info.id == "edu.fieldnotes"));
    assert_eq!(
        find("").iter().map(|i| i.info.id).collect::<Vec<_>>(),
        catalog
            .entries
            .iter()
            .map(|e| e.id.as_str())
            .collect::<Vec<_>>()
    );
    for filter in ["Installed", "Community", "Updates"] {
        assert!(
            browse(
                &catalog,
                &library,
                Search {
                    text: "AI",
                    filter,
                    ..Default::default()
                }
            )
            .is_empty()
        );
    }
    assert!(
        browse(
            &catalog,
            &library,
            Search {
                text: "AI",
                category: "Data Science",
                ..Default::default()
            }
        )
        .iter()
        .all(|i| i.info.category == "Data Science")
    );
    Ok(())
}

#[test]
fn marketplace_preserves_punctuation_in_short_language_names() -> Result<()> {
    use hall_pass::{
        Library,
        marketplace::{Search, browse},
    };
    let mut catalog = pinned()?;
    catalog.entries[0].title = "C# basics".into();
    let library = Library::default();
    for (text, count) in [("C#", 1), ("c# basics", 1), ("F#", 0), ("AI", 0)] {
        let query = Search {
            text,
            ..Default::default()
        };
        assert_eq!(browse(&catalog, &library, query).len(), count, "{text}");
    }
    Ok(())
}
