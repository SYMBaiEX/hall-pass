#![cfg_attr(
    all(windows, feature = "desktop", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use anyhow::Result;
#[cfg(not(all(target_os = "ios", feature = "desktop")))]
use anyhow::{Context, ensure};
#[cfg(not(all(target_os = "ios", feature = "desktop")))]
use hall_pass::registry::*;
use hall_pass::*;
#[cfg(not(all(target_os = "ios", feature = "desktop")))]
use std::{
    env,
    path::{Path, PathBuf},
};
#[cfg(feature = "desktop")]
mod ui;

// UIKit supplies scene restoration flags. Only the desktop executable accepts
// commands, so an iOS launch always opens the study workspace.
#[cfg(all(target_os = "ios", feature = "desktop"))]
fn main() -> Result<()> {
    std::fs::create_dir_all(local())?;
    #[cfg(all(target_abi = "sim", debug_assertions))]
    if std::env::var("HALL_PASS_ENGINE_SMOKE").as_deref() == Ok("1") {
        hall_pass::ios_engine_smoke::start();
    }
    ui::run();
    Ok(())
}

#[cfg(not(all(target_os = "ios", feature = "desktop")))]
fn main() -> Result<()> {
    let args = env::args().collect::<Vec<_>>();
    // A release launched from Explorer has no console. For CLI invocations
    // reuse the parent terminal, preserving any redirected standard handles.
    #[cfg(all(windows, feature = "desktop", not(debug_assertions)))]
    if args.len() > 1 {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn AttachConsole(process_id: u32) -> i32;
        }
        // SAFETY: ATTACH_PARENT_PROCESS is a constant and carries no pointers.
        unsafe { AttachConsole(u32::MAX) };
    }
    let path = || {
        args.get(2)
            .map(Path::new)
            .context("provide path to module.json")
    };
    match args.get(1).map(String::as_str) {
        Some("schema") => println!("{}", serde_json::to_string_pretty(&schema::schema(false))?),
        Some("registry-schema") => {
            println!("{}", serde_json::to_string_pretty(&schema::schema(true))?)
        }
        Some("validate") => {
            let m = parse(&read(path()?)?, false).with_context(|| args[2].clone())?;
            println!(
                "Valid · {} v{} · {} lessons",
                m.id,
                m.version,
                m.path().len()
            );
        }
        Some("check-registry") => {
            let p = path()?;
            let r = Registry::parse_manifest(&read(p)?)?;
            for e in r.entries {
                e.fetch(p.parent().unwrap())?;
                println!("{} verified", e.id)
            }
        }
        Some("install") => println!("{}", Library::scan().install(&local(), &read(path()?)?)?),
        Some("research") => {
            let query = args[2..].join(" ");
            let sources = research::search(&query)?;
            println!("{}", serde_json::to_string_pretty(&sources)?);
        }
        Some("marketplace") => marketplace_command(&args[2..])?,
        Some("audit" | "test-marketplace") => {
            let packages = args.get(2).map(PathBuf::from).unwrap_or_else(|| {
                checkout()
                    .unwrap_or_else(|| PathBuf::from("marketplace"))
                    .join("packages")
            });
            let empty = tempfile::tempdir()?;
            let lib = Library::load(&packages, empty.path());
            ensure!(
                lib.errors.is_empty() && !lib.modules.is_empty(),
                "{:?}",
                lib.errors
            );
            let mut failed = 0;
            for m in lib.modules {
                let ls = m.path();
                println!(
                    "{} • {} courses/projects • {} lessons",
                    m.title,
                    m.courses.len(),
                    ls.len()
                );
                if args[1] == "test-marketplace" {
                    for l in ls {
                        let e = &l.exercise;
                        let result = grade::evaluate(e, &e.solution);
                        if !result.pass {
                            eprintln!("{} failed: {}", l.id, result.output);
                            failed += 1
                        }
                    }
                }
            }
            ensure!(failed == 0, "{failed} solution(s) failed");
        }
        Some("list") => {
            let lib = Library::scan();
            for m in lib.modules {
                println!("{} v{} • {} lessons", m.id, m.version, m.path().len())
            }
            for err in lib.errors {
                eprintln!("{err}")
            }
        }
        Some("help" | "--help") => println!(
            "hall-pass [research QUERY | validate FILE | install FILE | list | schema | registry-schema | check-registry FILE | marketplace [list | install ID | remove ID] | audit [PACKAGES] | test-marketplace [PACKAGES]]"
        ),
        Some(x) if !x.starts_with("-psn") => anyhow::bail!("Unknown command. Try --help"),
        #[cfg(feature = "desktop")]
        _ => {
            std::fs::create_dir_all(local())?;
            ui::run()
        }
        #[cfg(not(feature = "desktop"))]
        _ => anyhow::bail!("CLI build. Use --help or build the desktop feature."),
    }
    Ok(())
}

#[cfg(not(all(target_os = "ios", feature = "desktop")))]
fn marketplace_command(args: &[String]) -> Result<()> {
    match args {
        [command, id] if command == "remove" => {
            Library::scan().remove(&local(), id)?;
            println!("Removed {id}. Progress retained.");
        }
        [] | [_] if args.is_empty() || args[0] == "list" => {
            for entry in marketplace_catalog()?.entries {
                println!("{} v{} • {}", entry.id, entry.version, entry.title);
            }
        }
        [command, id] if command == "install" => {
            let catalog = marketplace_catalog()?;
            let entry = catalog
                .entries
                .iter()
                .find(|e| &e.id == id)
                .with_context(|| format!("No listing for {id}"))?;
            let package = entry.fetch_current()?;
            println!(
                "{}",
                Library::scan().install_listing(&local(), entry, &package)?
            );
        }
        _ => anyhow::bail!("Use marketplace [list | install ID | remove ID]"),
    }
    Ok(())
}

#[cfg(not(all(target_os = "ios", feature = "desktop")))]
fn marketplace_catalog() -> Result<Registry> {
    if offline() && remote().is_some() {
        return Ok(Registry::cached());
    }
    Registry::sync().or_else(|error| {
        let previous = Registry::cached();
        if previous.entries.is_empty() {
            return Err(error);
        }
        eprintln!("Using cached catalog • {error}");
        Ok(previous)
    })
}
