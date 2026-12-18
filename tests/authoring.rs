use anyhow::Result;
use hall_pass::{practice::queue, registry::Listing, *};

#[test]
fn registry_schemas_track_the_cli_contract() -> Result<()> {
    for (catalog, snapshot) in [
        (
            false,
            include_str!("../marketplace/schemas/module.schema.json"),
        ),
        (
            true,
            include_str!("../marketplace/schemas/catalog.schema.json"),
        ),
    ] {
        assert_eq!(
            schema::schema(catalog),
            serde_json::from_str::<serde_json::Value>(snapshot)?
        );
    }
    Ok(())
}

#[test]
fn installed_example_is_searchable_and_reviews_survive_an_update() -> Result<()> {
    let root = tempfile::tempdir()?;
    let base = root.path().join("bundled");
    let installed = root.path().join("Modules");
    let cache = root.path().join("LastGood");
    std::fs::create_dir(&base)?;
    let scan = || Library::discover(&base, &installed, Some(&cache));
    let data = include_bytes!("../marketplace/packages/edu.fieldnotes.json");
    let catalog =
        registry::Registry::parse_manifest(include_bytes!("../marketplace/catalog.json"))?;
    let listing: &Listing = catalog
        .entries
        .iter()
        .find(|e| e.id == "edu.fieldnotes")
        .unwrap();
    assert_eq!(registry::digest(data), listing.sha256);
    let mut p = Profile::default();
    assert!(scan().modules.is_empty());
    let mut fork = parse(data, false)?;
    fork.id = "school.garden".into();
    scan().install(&installed, &serde_json::to_vec(&fork)?)?;
    let lib = scan();
    let labs = queue(&lib, &p, "", "Data Science", "Labs");
    assert_eq!(labs.len(), 1);
    assert_eq!(queue(&lib, &p, "", "Data Science", "Code").len(), 2);
    let (m, _, _, l) = lib.lookup(&labs[0]).unwrap();
    for step in m.ordered().take_while(|step| step.id != l.id) {
        p.completed.insert(m.credit(step), today());
    }
    p.submit(m, l, false, today());
    p.bookmarks.insert(m.uid(l));
    assert_eq!(queue(&lib, &p, "", "", "")[0], labs[0]);
    let mut edit = m.clone();
    let mut version = semver::Version::parse(&edit.version)?;
    version.patch += 1;
    edit.version = version.to_string();
    edit.title = "Garden Findings".into();
    std::fs::write(&lib.origins[&m.id], serde_json::to_vec(&edit)?)?;
    let lib = scan();
    assert!(lib.errors.is_empty(), "{:?}", lib.errors);
    assert_eq!(queue(&lib, &p, "garden findings", "", "History"), labs);
    assert_eq!(queue(&lib, &p, "", "", "Due"), labs);
    assert_eq!(queue(&lib, &p, "", "", "Bookmarks"), labs);
    assert!(queue(&lib, &p, "", "Quantum", "Labs").is_empty());
    Ok(())
}
