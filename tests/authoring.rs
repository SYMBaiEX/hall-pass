use anyhow::Result;
use hall_pass::{practice::queue, registry::Listing, *};

#[test]
fn registry_schemas_track_the_cli_contract() -> Result<()> {
    for (catalog, snapshot) in [
        (
            false,
            include_str!("../registry/schemas/module.schema.json"),
        ),
        (
            true,
            include_str!("../registry/schemas/catalog.schema.json"),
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
    let data = include_bytes!("../registry/packages/edu.fieldnotes.json");
    let catalog = registry::Registry::parse_manifest(include_bytes!("../registry/catalog.json"))?;
    let listing: &Listing = catalog
        .entries
        .iter()
        .find(|e| e.id == "edu.fieldnotes")
        .unwrap();
    assert_eq!(registry::digest(data), listing.sha256);
    let mut p = Profile::default();
    assert!(scan().modules.is_empty());
    scan().install(&installed, data)?;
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
    edit.version = "1.0.1".into();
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
