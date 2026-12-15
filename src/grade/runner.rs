//! Native code execution boundary. Discovery, import and validation never enter here.
use crate::{Exercise, resources};
#[cfg(target_os = "macos")]
use anyhow::Context as _;
use anyhow::{Result, bail, ensure};
use std::time::{Duration, Instant};
#[cfg(target_os = "macos")]
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
};
pub(super) fn execute(e: &Exercise, s: &str) -> Result<String> {
    ensure!(s.len() < 96000, "Editor limit is 96 KB");
    if e.kind == "sql" {
        let mut out = query(&e.tests, s)?;
        for (name, setup) in &e.files {
            out.push_str(&format!("--- {name} ---\n"));
            out.push_str(&query(setup, s).map_err(|err| anyhow::anyhow!("{name}: {err:#}"))?);
            ensure!(out.len() < 32768, "Limit the combined result to 32 KB");
        }
        return Ok(out);
    }
    let script = format!(
        "{}\n{}\n{}",
        e.files.values().cloned().collect::<Vec<_>>().join("\n"),
        s,
        e.tests
    );
    if e.kind == "py" {
        return python(&script);
    }
    javascript(&script, e.kind == "ts")
}

#[cfg(not(target_os = "macos"))]
fn python(_s: &str) -> Result<String> {
    bail!("Python requires a packaged isolated runner for this platform.")
}
#[cfg(target_os = "macos")]
fn python(s: &str) -> Result<String> {
    let mut dir = resources().join("python");
    if cfg!(debug_assertions) || !dir.is_dir() {
        let dev = resources().join(".build/python");
        if dev.exists() {
            dir = dev
        }
    }
    let python = dir.join("bin/python3.15");
    ensure!(
        python.is_file(),
        "Bundled Python missing. Rebuild with scripts/package.sh"
    );
    let policy = r#"(version 1)(deny default)
 (allow file-read-metadata (literal "/dev") (literal "/usr"))
 (allow file-read* (subpath "/System")(subpath "/usr/lib")(literal "/dev/null")(literal "/dev/urandom")(subpath (param "RUNTIME"))(literal "/"))
 (allow process-exec (literal (param "PYTHON")))
 (allow sysctl-read)"#;
    const RUN: &str = "import sys,resource
resource.setrlimit(resource.RLIMIT_CPU,(3,3))
exec(compile(sys.stdin.read(),'main.py','exec'),{'__name__':'__main__'})";
    let mut child = Command::new("/usr/bin/sandbox-exec")
        .env_clear()
        .current_dir("/")
        .args(["-D", &format!("RUNTIME={}", dir.display())])
        .args(["-D", &format!("PYTHON={}", python.display()), "-p", policy])
        .arg(python)
        .args(["-ISB", "-c", RUN])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Python runner unavailable")?;
    let mut input = child.stdin.take().unwrap();
    let bytes = s.as_bytes().to_vec();
    std::thread::spawn(move || {
        let _ = input.write_all(&bytes);
    });
    fn capture(r: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = r.take(32768).read_to_end(&mut b);
            b
        })
    }
    let out = capture(child.stdout.take().unwrap());
    let err = capture(child.stderr.take().unwrap());
    let start = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break s;
        }
        if start.elapsed() > Duration::from_secs(5) {
            let _ = child.kill();
            let _ = child.wait();
            bail!("Time limit reached. Check your loops.")
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let stderr = err.join().unwrap_or_default();
    ensure!(
        status.success(),
        "Python stopped ({status})\n{}",
        String::from_utf8_lossy(&stderr)
    );
    let output = out.join().unwrap_or_default();
    ensure!(output.len() < 32768, "Too much output. Print fewer rows.");
    Ok(String::from_utf8_lossy(&output).into())
}
fn javascript(s: &str, ts: bool) -> Result<String> {
    use rquickjs::{CatchResultExt, Context, Runtime};
    let rt = Runtime::new()?;
    rt.set_memory_limit(200 * 1024 * 1024);
    rt.set_max_stack_size(2 * 1024 * 1024);
    let start = Instant::now();
    rt.set_interrupt_handler(Some(Box::new(move || {
        start.elapsed() > Duration::from_secs(if ts { 12 } else { 3 })
    })));
    let ctx = Context::full(&rt)?;
    ctx.with(|cx| -> Result<String> {
        let eval = |src: &str| cx.eval::<String,_>(src).catch(&cx).map_err(|e|anyhow::anyhow!("{e}"));
        let src = if ts {
            let root = resources().join("Vendor/TypeScript/lib");
            cx.globals().set("lesson",s)?;
            let types = std::fs::read_to_string(root.join("lib.es5.d.ts"))?;
            cx.globals().set("library",types)?;
            let compiler = std::fs::read_to_string(root.join("typescript.js"))?;
            cx.eval::<(),_>(compiler).catch(&cx).map_err(|e|anyhow::anyhow!("{e}"))?;
            eval(include_str!("../typescript.js"))?
        } else {
            s.to_owned()
        };
        let log = "const output=[]; const console={log:(...args)=>output.push(args.map(String).join(' '))};";
        let output = eval(&format!("{log}\n{src}\n;output.join('\\n').slice(0,32768)"))?;
        ensure!(output.len()<32768,"Limit console output to 32 KB");
        Ok(output)
    })
}
fn query(schema: &str, s: &str) -> Result<String> {
    use rusqlite::{Connection, hooks::*, limits::Limit, types::ValueRef};
    let db = Connection::open_in_memory()?;
    db.execute_batch("PRAGMA temp_store=MEMORY; PRAGMA max_page_count=1024;")?;
    db.set_limit(Limit::SQLITE_LIMIT_LENGTH, 100000)?;
    db.set_limit(Limit::SQLITE_LIMIT_COLUMN, 100)?;
    db.authorizer(Some(|c: AuthContext| match c.action {
        AuthAction::Attach { .. }
        | AuthAction::Detach { .. }
        | AuthAction::Pragma { .. }
        | AuthAction::CreateVtable { .. } => Authorization::Deny,
        _ => Authorization::Allow,
    }));
    let start = Instant::now();
    db.progress_handler(1000, Some(move || start.elapsed() > Duration::from_secs(2)));
    db.execute_batch(schema)?;
    let mut q = db.prepare(s)?;
    let n = q.column_count();
    let mut rows = q.query([])?;
    let mut out = String::new();
    while let Some(row) = rows.next()? {
        for i in 0..n {
            if i > 0 {
                out.push(',')
            }
            out += &match row.get_ref(i)? {
                ValueRef::Integer(v) => v.to_string(),
                ValueRef::Real(v) => v.to_string(),
                ValueRef::Text(v) => String::from_utf8_lossy(v).into_owned(),
                ValueRef::Null => "NULL".into(),
                _ => "[bytes]".into(),
            };
        }
        out.push('\n');
        ensure!(out.len() < 32768, "Limit the result set to 32 KB")
    }
    Ok(out)
}

pub(super) fn experiment(text: &str) -> Result<String> {
    ensure!(text.len() < 96000, "Lab limit is 96 KB");
    python(text)
}
