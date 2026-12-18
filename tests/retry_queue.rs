use hall_pass::{Library, Profile, practice, today};

#[test]
fn missed_filter_is_recent_first_distinct_and_searchable() {
    let user = tempfile::tempdir().unwrap();
    let library = Library::load(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace/packages"),
        user.path(),
    );
    let module = library
        .modules
        .iter()
        .find(|m| m.id == "org.hallpass.general")
        .unwrap();
    let path = module.path();
    let mut profile = Profile::default();
    let misses =
        |p: &Profile, query| practice::queue(&library, p, query, &module.category, "Missed");
    assert!(misses(&profile, "").is_empty());
    profile.submit(module, path[0], true, today());
    for index in [0, 1, 0] {
        profile.submit(module, path[index], false, today());
    }
    assert_eq!(
        misses(&profile, ""),
        [module.uid(path[0]), module.uid(path[1])]
    );
    assert_eq!(misses(&profile, &path[0].title)[0], module.uid(path[0]));
    assert!(misses(&profile, "nothing_matches_this_991").is_empty());
    profile.submit(module, path[0], true, today());
    assert_eq!(misses(&profile, ""), [module.uid(path[1])]);
}
