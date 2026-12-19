//! Opt-in Debug simulator check. Run with SIMCTL_CHILD_HALL_PASS_ENGINE_SMOKE=1
//! xcrun simctl launch --terminate-running-process <device> <bundle-id>.
//! Read tmp/hall-pass-engine-smoke.txt under the app data container.
use crate::{Library, Profile, date, grade, registry::Registry};
use anyhow::{Context, Result, ensure};

pub fn start() {
    std::thread::spawn(|| {
        let report = std::env::temp_dir().join("hall-pass-engine-smoke.txt");
        let publish = |text: &str| {
            eprintln!("Hall Pass engine smoke {text}");
            if let Err(error) = crate::atomic(&report, text.as_bytes()) {
                eprintln!("Could not write {report:?} ({error})");
            }
        };
        publish("RUNNING");
        match check() {
            Ok(count) => publish(&format!(
                "PASS {count} offline installs, saved XP and reviews, JS, TS, SQL, Python, timeout and recovery, simulator Keychain and loopback callback"
            )),
            Err(error) => publish(&format!("FAIL {error:#}")),
        }
    });
}

fn check() -> Result<usize> {
    #[cfg(feature = "desktop")]
    crate::cloud::transport::simulator::check()?;
    let scratch = tempfile::tempdir()?;
    let installed = scratch.path().join("Modules");
    let empty = scratch.path().join("empty");
    std::fs::create_dir(&empty)?;
    let catalog = Registry::cached();
    ensure!(!catalog.entries.is_empty(), "No packaged paths");
    for entry in &catalog.entries {
        let bytes = entry.fetch_current()?;
        Library::load(&empty, &installed).install_listing(&installed, entry, &bytes)?;
    }
    let lib = Library::load(&empty, &installed);
    ensure!(lib.errors.is_empty(), "{:?}", lib.errors);
    ensure!(
        lib.modules.len() == catalog.entries.len(),
        "Incomplete install"
    );

    let file = scratch.path().join("profile.json");
    let mut profile = Profile::load(&file)?;
    let day = date("2026-12-19")?;
    for module in &lib.modules {
        let first = module.ordered().next().context("Missing first lesson")?;
        let ex = &first.exercise;
        let result = grade::evaluate(ex, &ex.solution);
        ensure!(result.pass, "{} {}", module.id, result.output);
        ensure!(profile.submit(module, first, true, day) == ex.xp);
    }
    profile.save(&file)?;
    let mut restored = Profile::load(&file)?;
    ensure!(profile.points == restored.points && profile.reviews == restored.reviews);
    for module in &lib.modules {
        let first = module.ordered().next().context("Missing first lesson")?;
        ensure!(restored.done(module, first));
        ensure!(
            restored.submit(module, first, true, day) == 0,
            "Duplicate XP"
        );
    }

    for kind in ["js", "ts", "sql", "py"] {
        let ex = lib
            .modules
            .iter()
            .flat_map(|m| m.ordered())
            .map(|l| &l.exercise)
            .find(|e| e.kind == kind)
            .with_context(|| format!("Missing {kind} lesson"))?;
        let result = grade::evaluate(ex, &ex.solution);
        ensure!(result.pass, "{kind} {}", result.output);
    }
    let python = grade::experiment_python;
    ensure!(
        python("import math, hashlib, heapq, collections, json\nprint(math.factorial(5))")?
            == "120\n"
    );
    ensure!(python("print(1/0)").is_err_and(|e| e.to_string().contains("ZeroDivisionError")));
    ensure!(python("print('x' * 40000)").is_err());
    ensure!(python("while True: pass").is_err_and(|e| e.to_string().contains("timed out")));
    ensure!(python("print('done')")? == "done\n");
    Ok(lib.modules.len())
}
