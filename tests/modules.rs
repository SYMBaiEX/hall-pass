//! Module contracts use isolated directories, a fixed study day and in-memory registry responses.
use anyhow::Result;
use chrono::Days;
use hall_pass::{
    APP, Library, Profile, date, parse,
    registry::{Registry, digest},
    stamp,
};
use serde_json::{Value, json, to_vec};
use std::fs;
use tempfile::tempdir;

const DEMO: &str = "org.school.demo";
const FIRST: &str = "org.school.demo/add";
const BUNDLED: &str = "org.hallpass.example";

fn package(id: &str, version: &str) -> Value {
    let lesson = json!({
        "id":"add","title":"Add one","body":"Count both dots.","assets":["dots"],
        "exercise":{"id":"total","kind":"answer","task":"Find 1 + 1.","solution":"2",
            "hint":"Start at one.","feedback":"The next integer is two.","xp":10}
    });
    let course = json!({
        "id":"sums","title":"Sums","description":"Add two terms.",
        "section":"Counting","project":false,
        "chapters":[{"id":"pairs","title":"Pairs","lessons":[lesson]}]
    });
    json!({
        "format":1, "id":id, "version":version, "requires":format!("={APP}"),
        "title":"Arithmetic", "description":"Count objects.", "author":"Sample School",
        "license":"MIT", "category":"Math", "difficulty":"Beginner", "tags":["addition"],
        "objectives":["Add small integers"], "prerequisites":[], "minutes":5,
        "published":"2026-12-01", "revised":"2026-12-10", "certificate":true,
        "assets":[{"id":"dots", "kind":"text", "caption":"Pair", "data":"• •"}],
        "courses":[course]
    })
}

fn lessons(m: &mut Value) -> &mut Vec<Value> {
    m["courses"][0]["chapters"][0]["lessons"]
        .as_array_mut()
        .unwrap()
}

#[test]
fn checks_format_compatibility_identifiers_and_lesson_contracts() -> Result<()> {
    let sample = package(DEMO, "1.0.0");
    parse(&to_vec(&sample)?, false)?;
    let official = to_vec(&package(BUNDLED, "1.0.0"))?;
    parse(&official, true)?;
    assert!(parse(&official, false).is_err());
    assert!(parse(format!("{sample} {{}}").as_bytes(), false).is_err());
    for (field, bad) in [
        ("id", json!("demo")),
        ("format", json!(2)),
        ("version", json!("v1")),
        ("requires", json!(">10000.0.0")),
        ("author", json!("  ")),
        ("revised", json!("2026-11-30")),
        ("published", json!("2026-02-30")),
        ("unknown", json!(true)),
        ("assets", json!([])),
        ("dependencies", json!({(DEMO):"*"})),
        ("dependencies", json!({"org.school.more":"??"})),
    ] {
        let mut m = sample.clone();
        m[field] = bad;
        assert!(
            parse(&to_vec(&m)?, false).is_err(),
            "accepted malformed field {field}"
        );
    }
    for patch in [
        json!({"kind":"other"}),
        json!({"xp":0}),
        json!({"task":""}),
        json!({"kind":"py","starter":"print(1)"}),
        json!({"kind":"pick","options":["2","2"]}),
        json!({"kind":"pick","options":["1","3"]}),
        json!({"kind":"order","options":["1","2"]}),
        json!({"kind":"tlv","solution":"5"}),
    ] {
        let mut m = sample.clone();
        lessons(&mut m)[0]["exercise"]
            .as_object_mut()
            .unwrap()
            .extend(patch.as_object().unwrap().clone());
        assert!(
            parse(&to_vec(&m)?, false).is_err(),
            "accepted malformed exercise {patch}"
        );
    }
    let mut m = sample.clone();
    let mut second = lessons(&mut m)[0].clone();
    second["id"] = json!("another");
    lessons(&mut m).push(second);
    assert!(parse(&to_vec(&m)?, false).is_err(), "duplicate exercise ID");
    lessons(&mut m)[1]["exercise"] = Value::Null;
    let err = parse(&to_vec(&m)?, false).unwrap_err();
    assert!(err.to_string().contains("lessons[1].exercise"), "{err:#}");
    Ok(())
}

#[test]
fn upgrades_and_reinstalls_preserve_progress_without_double_credit() -> Result<()> {
    let tmp = tempdir()?;
    let bundled = tmp.path().join("bundled");
    let installed = tmp.path().join("installed");
    let profile = tmp.path().join("profile.json");
    fs::create_dir(&bundled)?;
    fs::write(
        bundled.join("first.json"),
        to_vec(&package(BUNDLED, "1.0.0"))?,
    )?;
    let scan = || Library::load(&bundled, &installed);
    let initial = scan();
    assert!(initial.errors.is_empty());
    assert_eq!(initial.modules.len(), 1);
    let v1 = to_vec(&package(DEMO, "1.0.0"))?;
    initial.install(&installed, &v1)?;
    let current = scan();
    assert!(current.errors.is_empty());
    let file = &current.origins[DEMO];
    let (m, _, _, l) = current.lookup(FIRST).unwrap();
    let mut p = Profile::load(&profile)?;
    let day = date("2026-12-15")?;
    p.active = m.uid(l);
    p.bookmarks.insert(m.uid(l));
    p.notes.insert(m.uid(l), "Note".into());
    p.drafts.insert(m.credit(l), "2".into());
    assert_eq!(p.submit(m, l, false, day), 0);
    assert!(p.credentials.is_empty());
    assert_eq!(p.submit(m, l, true, day), 10);
    assert_eq!(p.submit(m, l, true, day), 0);
    assert_eq!(p.reviews[&m.credit(l)], (day + Days::new(1), 1));
    assert_eq!(p.credentials[DEMO], day);
    assert_eq!(p.chests.len(), 1);
    assert_eq!(p.courses.len(), 1);
    let (other, _, _, same_id) = current.lookup("org.hallpass.example/add").unwrap();
    assert!(!p.done(other, same_id));
    p.save(&profile)?;

    for version in ["0.9.0", "1.0.0", "1.0.0+rebuild", "2.0.0"] {
        assert!(
            current
                .install(&installed, &to_vec(&package(DEMO, version))?)
                .is_err(),
            "accepted {version}"
        );
    }
    for pointer in [
        "/courses/0/id",
        "/courses/0/chapters/0/id",
        "/courses/0/chapters/0/lessons/0/id",
        "/courses/0/chapters/0/lessons/0/exercise/id",
    ] {
        let mut changed = package(DEMO, "1.1.0");
        *changed.pointer_mut(pointer).unwrap() = json!("renamed");
        let data = to_vec(&changed)?;
        parse(&data, false)?;
        assert!(
            current.install(&installed, &data).is_err(),
            "accepted ID change {pointer}"
        );
    }
    let mut changed = package(DEMO, "1.1.0");
    let ex = &mut lessons(&mut changed)[0]["exercise"];
    ex["kind"] = json!("pick");
    ex["options"] = json!(["1", "2"]);
    let data = to_vec(&changed)?;
    parse(&data, false)?;
    assert!(current.install(&installed, &data).is_err());
    assert!(current.install(&installed, b"{").is_err());
    assert_eq!(fs::read(file)?, v1);

    let mut update = package(DEMO, "1.1.0");
    update["title"] = json!("Arithmetic revisited");
    let mut second = lessons(&mut update)[0].clone();
    second["id"] = json!("recap");
    second["exercise"]["id"] = json!("count");
    lessons(&mut update).push(second);
    let v2 = to_vec(&update)?;
    let before = stamp(&installed);
    current.install(&installed, &v2)?;
    assert_ne!(before, stamp(&installed));
    let updated = scan();
    assert!(updated.errors.is_empty());
    let mut p = Profile::load(&profile)?;
    assert_eq!(updated.next(&p).as_deref(), Some("org.school.demo/recap"));
    let (m, _, _, l) = updated.lookup(FIRST).unwrap();
    assert_eq!(m.version, "1.1.0");
    assert_eq!(p.count(m, &m.path()), 1);
    assert!(p.done(m, l));
    assert_eq!(p.submit(m, m.path()[1], true, day + Days::new(1)), 10);
    assert_eq!(p.credentials[DEMO], day);
    assert!(p.certificate_titles[DEMO].contains("1.0.0"));
    p.save(&profile)?;

    fs::remove_file(file)?;
    let removed = scan();
    assert!(removed.lookup(FIRST).is_none());
    assert_eq!(
        removed.next(&p).as_deref(),
        Some("org.hallpass.example/add")
    );
    removed.install(&installed, &v2)?;
    let restored = scan();
    let (m, _, _, l) = restored.lookup(FIRST).unwrap();
    let mut p = Profile::load(&profile)?;
    assert_eq!(p.notes[FIRST], "Note");
    assert_eq!(p.drafts[&m.credit(l)], "2");
    assert!(p.bookmarks.contains(FIRST));
    assert_eq!(p.history.len(), 4);
    assert_eq!(p.record, 2);
    assert_eq!(p.count(m, &m.path()), 2);
    assert_eq!(p.submit(m, l, true, day + Days::new(1)), 0);
    assert_eq!(p.xp(), 20);
    Ok(())
}

fn dependent(id: &str, dep: &str, req: &str) -> Value {
    let mut m = package(id, "1.0.0");
    m["dependencies"] = json!({(dep):req});
    m
}

#[test]
fn discovery_resolves_out_of_order_files_and_reports_isolated_errors() -> Result<()> {
    let bundled = tempdir()?;
    let local = tempdir()?;
    let put = |file: &str, m: Value| fs::write(local.path().join(file), m.to_string());
    put("a.json", dependent("org.school.a", "org.school.b", "^1"))?;
    put("b.json", dependent("org.school.b", DEMO, "^1"))?;
    put("c.json", dependent("org.school.c", "org.school.d", "^1"))?;
    put("d.json", dependent("org.school.d", "org.school.c", "^1"))?;
    put(
        "missing.json",
        dependent("org.school.e", "org.school.missing", "^1"),
    )?;
    put("v1.json", package(DEMO, "1.0.0"))?;
    put("v2.json", package(DEMO, "1.2.0"))?;
    put("reserved.json", package(BUNDLED, "1.0.0"))?;
    fs::write(local.path().join("broken.json"), b"{")?;
    fs::write(local.path().join("ignore.txt"), b"{")?;
    let lib = Library::load(bundled.path(), local.path());
    assert_eq!(lib.modules.len(), 3);
    assert!(lib.lookup("org.school.a/add").is_some());
    assert_eq!(lib.lookup(FIRST).unwrap().0.version, "1.2.0");
    assert_eq!(lib.origins[DEMO], local.path().join("v2.json"));
    let errors = lib.errors.join("\n");
    for file in [
        "c.json",
        "d.json",
        "missing.json",
        "v1.json",
        "reserved.json",
        "broken.json",
    ] {
        assert!(
            errors.contains(file),
            "no diagnostic for {file} in {errors}"
        );
    }
    assert!(!errors.contains("ignore.txt"));
    Ok(())
}

#[test]
fn install_checks_caret_ranges_and_both_directions_of_dependencies() -> Result<()> {
    let bundled = tempdir()?;
    let local = tempdir()?;
    let scan = || Library::load(bundled.path(), local.path());
    let install = |m: Value| -> Result<_> { scan().install(local.path(), &to_vec(&m)?) };
    let child = dependent("org.school.child", DEMO, "^0.1");
    assert!(install(child.clone()).is_err());
    install(package(DEMO, "0.1.0"))?;
    assert!(install(package(DEMO, "0.2.0")).is_err());
    install(package(DEMO, "0.1.1"))?;
    assert!(install(dependent("org.school.child", DEMO, "^1")).is_err());
    install(child)?;
    install(dependent("org.school.grandchild", "org.school.child", "^1"))?;
    let mut circular = package(DEMO, "0.1.2");
    circular["dependencies"] = json!({"org.school.grandchild":"^1"});
    let err = install(circular).unwrap_err();
    assert!(err.to_string().contains("cycle"), "{err:#}");
    install(dependent("org.school.pin", DEMO, "=0.1.1"))?;
    assert!(install(package(DEMO, "0.1.2")).is_err());
    let lib = scan();
    assert!(lib.errors.is_empty(), "{:?}", lib.errors);
    assert_eq!(lib.modules.len(), 4);
    assert_eq!(lib.lookup(FIRST).unwrap().0.version, "0.1.1");
    Ok(())
}

fn catalog(data: &[u8]) -> Result<Value> {
    let m = parse(data, false)?;
    Ok(json!({"format":1,"entries":[{
        "id":m.id,"version":m.version,"title":m.title,"description":m.description,
        "category":m.category,"author":m.author,"difficulty":m.difficulty,
        "license":m.license,"tags":m.tags,"minutes":m.minutes,"prerequisites":m.prerequisites,
        "package":format!("packages/{}.json",m.id),"sha256":digest(data)
    }]}))
}

#[test]
fn failed_refresh_preserves_cache_and_fetch_checks_package_identity() -> Result<()> {
    let tmp = tempdir()?;
    let root = tmp.path();
    let cache = root.join("cache/catalog.json");
    let package = to_vec(&package(DEMO, "1.0.0"))?;
    let manifest = catalog(&package)?;
    let bytes = to_vec(&manifest)?;
    let catalog = Registry::refresh(|| Ok(bytes.clone()), &cache)?;
    let listing = &catalog.entries[0];
    fs::create_dir(root.join("packages"))?;
    let file = root.join(&listing.package);
    fs::write(&file, &package)?;
    assert_eq!(listing.fetch(root)?, package);
    let mut changed = listing.clone();
    changed.author = "Different author".into();
    assert!(changed.fetch(root).is_err());
    fs::write(&file, [package.as_slice(), b"\n"].concat())?;
    assert!(listing.fetch(root).is_err());
    assert!(Registry::refresh(|| anyhow::bail!("offline"), &cache).is_err());
    assert!(Registry::refresh(|| Ok(b"bad JSON".to_vec()), &cache).is_err());
    for (field, bad) in [
        ("id", "org.hallpass.example"),
        ("sha256", "123"),
        ("version", "next"),
        ("package", "packages/other.json"),
        (
            "package",
            "https://raw.githubusercontent.com/example/course/main/module.json",
        ),
    ] {
        let mut malformed = manifest.clone();
        malformed["entries"][0][field] = json!(bad);
        assert!(
            Registry::refresh(|| Ok(to_vec(&malformed)?), &cache).is_err(),
            "accepted {bad}"
        );
    }
    let duplicate = json!({"format":1,"entries":[listing,listing]});
    assert!(Registry::refresh(|| Ok(to_vec(&duplicate)?), &cache).is_err());
    assert_eq!(fs::read(&cache)?, bytes);
    fs::write(&file, &package)?;
    let recovered = Registry::parse_manifest(&fs::read(&cache)?)?;
    assert_eq!(recovered.entries[0].fetch(root)?, package);
    Ok(())
}
#[test]
fn direct_replacement_preserves_the_last_accepted_file_until_deletion() -> Result<()> {
    let bundled = tempdir()?;
    let local = tempdir()?;
    let cache = tempdir()?;
    let scan = || Library::discover(bundled.path(), local.path(), Some(cache.path()));
    let file = local.path().join("custom.json");
    let backup = cache.path().join("custom.json");
    let initial = package(DEMO, "1.0.0");
    fs::write(&file, to_vec(&initial)?)?;
    assert!(scan().errors.is_empty());
    let saved = fs::read(&backup)?;
    fs::write(&file, serde_json::to_vec_pretty(&initial)?)?;
    assert!(scan().errors.is_empty());
    let mut renamed = initial.clone();
    renamed["title"] = json!("Changed without a new version");
    let mut broken = package(DEMO, "1.0.1");
    lessons(&mut broken)[0]["exercise"]["id"] = json!("lost");
    for data in [
        b"{".to_vec(),
        to_vec(&renamed)?,
        to_vec(&broken)?,
        to_vec(&package(DEMO, "2.0.0"))?,
        to_vec(&package("org.school.other", "1.0.0"))?,
        to_vec(&dependent(DEMO, "org.school.missing", "^1"))?,
    ] {
        fs::write(&file, &data)?;
        let lib = scan();
        assert!(!lib.errors.is_empty());
        assert_eq!(lib.lookup(FIRST).unwrap().0.title, "Arithmetic");
        assert_eq!(lib.origins[DEMO], file);
        assert_eq!(fs::read(&file)?, data);
        assert_eq!(fs::read(&backup)?, saved);
    }
    renamed["version"] = json!("1.0.1");
    renamed["title"] = json!("New title");
    fs::write(&file, to_vec(&renamed)?)?;
    let lib = scan();
    assert!(lib.errors.is_empty(), "{:?}", lib.errors);
    fs::write(&file, b"partial")?;
    assert_eq!(scan().lookup(FIRST).unwrap().0.title, "New title");
    fs::remove_file(&file)?;
    assert!(scan().modules.is_empty());
    assert!(!backup.exists());
    fs::write(&file, to_vec(&package("org.school.other", "1.0.0"))?)?;
    assert!(scan().lookup("org.school.other/add").is_some());
    Ok(())
}

#[test]
fn direct_updates_respect_pins_and_allow_coordinated_dependency_changes() -> Result<()> {
    let bundled = tempdir()?;
    let local = tempdir()?;
    let cache = tempdir()?;
    let scan = || Library::discover(bundled.path(), local.path(), Some(cache.path()));
    let child = local.path().join("a.json");
    let parent = local.path().join("z.json");
    let mut pin = dependent("org.school.child", DEMO, "=1.0.0");
    fs::write(&child, to_vec(&pin)?)?;
    fs::write(&parent, to_vec(&package(DEMO, "1.0.0"))?)?;
    assert!(scan().errors.is_empty());
    fs::write(&parent, to_vec(&package(DEMO, "1.1.0"))?)?;
    let lib = scan();
    assert!(!lib.errors.is_empty());
    assert_eq!(lib.modules.len(), 2);
    assert_eq!(lib.lookup(FIRST).unwrap().0.version, "1.0.0");
    pin["version"] = json!("1.0.1");
    pin["dependencies"][DEMO] = json!("=1.1.0");
    fs::write(&child, to_vec(&pin)?)?;
    let lib = scan();
    assert!(lib.errors.is_empty(), "{:?}", lib.errors);
    assert_eq!(lib.modules.len(), 2);
    assert_eq!(lib.lookup(FIRST).unwrap().0.version, "1.1.0");
    let mut missing = dependent("org.school.child", "org.school.missing", "^1");
    missing["version"] = json!("1.0.2");
    fs::write(&child, to_vec(&missing)?)?;
    let lib = scan();
    assert!(!lib.errors.is_empty());
    assert_eq!(
        lib.lookup("org.school.child/add").unwrap().0.version,
        "1.0.1"
    );
    fs::remove_file(parent)?;
    assert!(scan().modules.is_empty());
    Ok(())
}
