//! Trusted registry boundaries tested with no external requests.
use anyhow::Result;
use hall_pass::registry::Registry;
use serde_json::{json, to_vec};
use std::{fs, path::Path};
use tempfile::tempdir;

const LOCAL: &[u8] = include_bytes!("../registry/catalog.json");
const PACKAGE: &[u8] = include_bytes!("../registry/packages/edu.fieldnotes.json");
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
fn offline_reopen_and_fallback_never_replace_a_good_cache_on_error() -> Result<()> {
    let tmp = tempdir()?;
    let cache = tmp.path().join("cache/catalog.json");
    let bundled = tmp.path().join("catalog.json");
    fs::write(&bundled, LOCAL)?;
    let bytes = to_vec(&pinned()?)?;
    Registry::sync_with(Some(SOURCE), &cache, &bundled, |url| {
        assert_eq!(url, SOURCE);
        Ok(bytes.clone())
    })?;
    assert!(
        Registry::sync_with(
            Some("https://example.com/catalog.json"),
            &cache,
            &bundled,
            |_| panic!("unexpected request")
        )
        .is_err()
    );
    assert!(
        Registry::sync_with(Some(SOURCE), &cache, &bundled, |_| anyhow::bail!("offline")).is_err()
    );
    assert!(Registry::sync_with(Some(SOURCE), &cache, &bundled, |_| Ok(LOCAL.to_vec())).is_err());
    assert_eq!(fs::read(&cache)?, bytes);
    assert_eq!(
        to_vec(&Registry::cached_from(&cache, &bundled, true))?,
        bytes
    );
    let local = to_vec(&Registry::parse_manifest(LOCAL)?)?;
    assert_eq!(
        to_vec(&Registry::cached_from(&cache, &bundled, false))?,
        local
    );
    fs::write(&cache, b"truncated")?;
    assert_eq!(
        to_vec(&Registry::cached_from(&cache, &bundled, true))?,
        local
    );
    Registry::sync_with(None, &cache, &bundled, |_| {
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
    lib.modules.push(parse(PACKAGE, false)?);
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
