//! Release workload using the shipped catalogs, without touching a learner's profile.
use hall_pass::{Library, Profile, practice, resources, today};
use std::{hint::black_box, time::Instant};
fn measure(name: &str, n: usize, mut run: impl FnMut() -> usize) {
    let expected = run();
    assert!(expected > 0);
    let start = Instant::now();
    for _ in 0..n {
        assert_eq!(black_box(run()), expected);
    }
    println!(
        "{name} {} {expected}",
        start.elapsed().as_nanos() / n as u128
    );
}
fn main() {
    let tmp = tempfile::tempdir().unwrap();
    let load = || Library::load(&resources().join("marketplace/packages"), tmp.path());
    let lib = load();
    assert!(lib.errors.is_empty() && lib.modules.len() >= 9);
    let p = Profile {
        in_plan: true,
        ..Default::default()
    };
    let next = lib.next(&p).unwrap();
    assert!(next.starts_with("org.hallpass.general/ge01-"));
    measure("resume_ns", 4000, || {
        let key = lib.next(black_box(&p)).unwrap();
        assert_eq!(key, next);
        key.len()
    });
    let mut graduate = Profile::default();
    let date = today();
    for m in &lib.modules {
        for l in m.path() {
            graduate.submit(m, l, true, date);
        }
    }
    let total = graduate.completed.len();
    assert!(total > 800);
    measure("practice_ns", 250, || {
        let list = practice::available(&lib, black_box(&graduate), "", "", "");
        assert_eq!(list.len(), total);
        assert!(practice::recommend_from(&lib, &graduate, &list).is_none());
        list.len()
    });
    let path = tmp.path().join("progress");
    measure("save_ns", 22, || {
        graduate.save(&path).unwrap();
        std::fs::metadata(&path).unwrap().len() as usize
    });
    let saved = Profile::load(&path).unwrap();
    assert_eq!(saved.completed, graduate.completed);
    measure("load_resume_ns", 10, || {
        let full = load();
        assert!(full.errors.is_empty());
        assert_eq!(full.next(&p).unwrap(), next);
        full.modules.iter().map(|m| m.path().len()).sum()
    });
}
