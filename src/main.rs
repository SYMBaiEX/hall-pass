use anyhow::{Context, Result, ensure};
use hall_pass::{registry::*, *};
use std::{env, path::Path};
#[cfg(feature = "desktop")]
mod ui;
fn main() -> Result<()> {
    let args = env::args().collect::<Vec<_>>();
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
        Some("audit" | "test-builtins") => {
            let empty = tempfile::tempdir()?;
            let lib = Library::load(&resources().join("modules"), empty.path());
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
                if args[1] == "test-builtins" {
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
            "hall-pass [validate FILE | install FILE | list | schema | registry-schema | check-registry FILE | audit | test-builtins]"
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
