//! Native code execution boundary. Discovery, import and validation never enter here.
use crate::{Exercise, resources};
#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
use anyhow::Context as _;
#[cfg(not(target_os = "ios"))]
use anyhow::bail;
use anyhow::{Result, ensure};
use std::time::{Duration, Instant};
#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
};

const INPUT_LIMIT: usize = 96_000;
const OUTPUT_LIMIT: usize = 32_768;
const ERROR_LIMIT: usize = 3_000;
const JAVASCRIPT_MEMORY_LIMIT: usize = 200 * 1024 * 1024;

pub(super) fn execute(e: &Exercise, s: &str) -> Result<String> {
    validate(e, s)?;
    execute_inner(e, s).map_err(bounded_error)
}

fn validate(e: &Exercise, s: &str) -> Result<()> {
    ensure!(s.len() < INPUT_LIMIT, "Editor limit is 96 KB.");
    ensure!(
        matches!(e.kind.as_str(), "py" | "js" | "ts" | "sql"),
        "Unsupported exercise runtime."
    );
    ensure!(
        e.files.len() <= 6 && e.files.keys().all(|name| crate::slug(name)),
        "Invalid exercise files."
    );
    let harness = e.tests.len() + e.files.values().map(String::len).sum::<usize>();
    ensure!(harness < INPUT_LIMIT, "Exercise harness limit is 96 KB.");
    Ok(())
}

fn bounded_error(err: anyhow::Error) -> anyhow::Error {
    let text = format!("{err:#}");
    if text.len() <= ERROR_LIMIT {
        return err;
    }
    let mut start = text.len() - ERROR_LIMIT;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    anyhow::anyhow!("{}", &text[start..])
}

fn execute_inner(e: &Exercise, s: &str) -> Result<String> {
    #[cfg(target_os = "ios")]
    if e.kind == "py" {
        return ios_python::run(s, &e.tests, &e.files);
    }
    if e.kind == "sql" {
        let mut out = query(&e.tests, s)?;
        for (name, setup) in &e.files {
            out.push_str(&format!("--- {name} ---\n"));
            out.push_str(&query(setup, s).map_err(|err| anyhow::anyhow!("{name}: {err:#}"))?);
            ensure!(
                out.len() < OUTPUT_LIMIT,
                "Limit the combined result to 32 KB"
            );
        }
        return Ok(out);
    }
    let script = format!(
        "{}\n{}\n{}",
        e.files.values().cloned().collect::<Vec<_>>().join("\n"),
        s,
        e.tests
    );
    #[cfg(not(target_os = "ios"))]
    if e.kind == "py" {
        return python(&script);
    }
    let typescript = e.kind == "ts";
    #[cfg(any(target_os = "ios", windows, target_os = "linux"))]
    {
        // Worker stacks can be smaller than the QuickJS 2 MiB JS stack
        // limit. Leave room for the native compiler and interpreter as well.
        std::thread::Builder::new()
            .name("Hall Pass JavaScript".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(move || javascript(&script, typescript))?
            .join()
            .map_err(|_| anyhow::anyhow!("The JavaScript runner stopped."))?
    }
    #[cfg(not(any(target_os = "ios", windows, target_os = "linux")))]
    javascript(&script, typescript)
}

#[cfg(target_os = "ios")]
#[path = "ios_python.rs"]
mod ios_python;

#[cfg(target_os = "ios")]
fn python(s: &str) -> Result<String> {
    ios_python::run(s, "", &Default::default())
}

#[cfg(not(any(target_os = "macos", target_os = "ios", windows, target_os = "linux")))]
fn python(_s: &str) -> Result<String> {
    bail!("Python requires a packaged isolated runner for this platform.")
}
// Darwin rejects Linux-style address space limits for the bundled interpreter.
// Measure the child from the parent so learner code cannot disable the check.
#[cfg(target_os = "macos")]
fn python_resident_bytes(pid: u32) -> Option<u64> {
    use libc::{PROC_PIDTASKINFO, proc_pidinfo, proc_taskinfo};
    let mut info = std::mem::MaybeUninit::<proc_taskinfo>::uninit();
    let len = std::mem::size_of::<proc_taskinfo>() as i32;
    // SAFETY: PROC_PIDTASKINFO writes exactly one proc_taskinfo to our buffer.
    // Read it only after checking the kernel returned the full structure.
    unsafe {
        let n = proc_pidinfo(
            pid as i32,
            PROC_PIDTASKINFO,
            0,
            info.as_mut_ptr().cast(),
            len,
        );
        (n == len).then(|| info.assume_init().pti_resident_size)
    }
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
    let mut cmd = Command::new("/usr/bin/sandbox-exec");
    cmd.current_dir("/")
        .args(["-D", &format!("RUNTIME={}", dir.display())])
        .args(["-D", &format!("PYTHON={}", python.display()), "-p", policy])
        .arg(python)
        .args(["-ISB", "-c", RUN]);
    run_python(cmd, s)
}

#[cfg(any(windows, target_os = "linux"))]
fn python(s: &str) -> Result<String> {
    // Only use the packaged runtime. A working directory or PATH entry must
    // never select the interpreter that runs an exercise.
    let exe = std::env::current_exe()?;
    let bin = exe.parent().context("App directory missing")?;
    #[cfg(windows)]
    let dir = bin.join("python");
    #[cfg(target_os = "linux")]
    let dir = bin.join("../Resources/python");
    wasi_python(&dir, s)
}

#[cfg(any(windows, target_os = "linux", all(test, target_os = "macos")))]
fn wasi_python(dir: &std::path::Path, s: &str) -> Result<String> {
    let runtime = dir.join(if cfg!(windows) {
        "wasmtime.exe"
    } else {
        "wasmtime"
    });
    let module = dir.join("python.wasm");
    ensure!(
        runtime.is_file() && module.is_file(),
        "Bundled Python missing. Reinstall Hall Pass."
    );
    // WASI gets only standard streams. No host directories, environment,
    // network or precompiled native modules are granted to Python.
    let mut cmd = Command::new(runtime);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd.current_dir(dir)
        .args(["run", "-C", "cache=n", "-W", "max-memory-size=536870912"])
        .arg(module)
        .args([
            "-ISB",
            "-c",
            "import sys;exec(compile(sys.stdin.read(),'main.py','exec'),{'__name__':'__main__'})",
        ]);
    run_python(cmd, s)
}

#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
fn run_python(mut cmd: Command, s: &str) -> Result<String> {
    let mut child = cmd
        .env_clear()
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
            let _ = r.take(OUTPUT_LIMIT as u64).read_to_end(&mut b);
            b
        })
    }
    let out = capture(child.stdout.take().unwrap());
    let err = capture(child.stderr.take().unwrap());
    let start = Instant::now();
    #[cfg(target_os = "macos")]
    let mut missed_samples = 0;
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break s;
        }
        #[cfg(target_os = "macos")]
        match python_resident_bytes(child.id()) {
            Some(bytes) if bytes <= 512 * 1024 * 1024 => missed_samples = 0,
            // Darwin may temporarily hide task information during exec or exit.
            // Recheck wait status on the next tick, but bound the monitoring gap.
            None if missed_samples < 2 => missed_samples += 1,

            size => {
                if let Some(status) = child.try_wait()? {
                    break status;
                }
                let _ = child.kill();
                let _ = child.wait();
                ensure!(size.is_some(), "Cannot monitor Python memory usage.");
                bail!("Memory limit reached. Try a smaller input.");
            }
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
    ensure!(
        output.len() < OUTPUT_LIMIT,
        "Too much output. Print fewer rows."
    );
    Ok(String::from_utf8_lossy(&output).into())
}
fn javascript(s: &str, ts: bool) -> Result<String> {
    use rquickjs::{CatchResultExt, Context, Runtime};
    let rt = Runtime::new()?;
    rt.set_memory_limit(JAVASCRIPT_MEMORY_LIMIT);
    rt.set_max_stack_size(2 * 1024 * 1024);
    let start = Instant::now();
    rt.set_interrupt_handler(Some(Box::new(move || {
        start.elapsed() > Duration::from_secs(if ts { 12 } else { 3 })
    })));
    let ctx = Context::full(&rt)?;
    ctx.with(|cx| -> Result<String> {
        let eval = |src: &str| {
            cx.eval::<String, _>(src)
                .catch(&cx)
                .map_err(|e| anyhow::anyhow!("{e}"))
        };
        let src = if ts {
            let root = resources().join("Vendor/TypeScript/lib");
            cx.globals().set("lesson", s)?;
            let types = std::fs::read_to_string(root.join("lib.es5.d.ts"))?;
            cx.globals().set("library", types)?;
            let compiler = std::fs::read_to_string(root.join("typescript.js"))?;
            cx.eval::<(), _>(compiler)
                .catch(&cx)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            eval(include_str!("../typescript.js"))?
        } else {
            s.to_owned()
        };
        let log = r#"const output=[];
const console=(()=>{
let outputBytes=0;
return {log:(...args)=>{
  const line=args.map(String).join(' ');
  let size=0;
  for(let i=0;i<line.length;i++){
    const code=line.charCodeAt(i);
    if(code<128) size+=1;
    else if(code<2048) size+=2;
    else if(code>=55296&&code<=56319&&i+1<line.length&&line.charCodeAt(i+1)>=56320&&line.charCodeAt(i+1)<=57343){
      size+=4;
      i++;
    } else size+=3;
  }
  outputBytes+=size+1;
  if(outputBytes>=32768) throw Error('Limit console output to 32 KB');
  output.push(line);
}}})();"#;
        let output = eval(&format!(
            "{log}\n{src}\n;output.length?output.join('\\n')+'\\n':''"
        ))?;
        ensure!(output.len() < OUTPUT_LIMIT, "Limit console output to 32 KB");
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
        | AuthAction::CreateVtable { .. }
        | AuthAction::DropVtable { .. }
        | AuthAction::Unknown { .. } => Authorization::Deny,
        AuthAction::Function { function_name }
            if function_name.eq_ignore_ascii_case("load_extension") =>
        {
            Authorization::Deny
        }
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
        ensure!(out.len() < OUTPUT_LIMIT, "Limit the result set to 32 KB")
    }
    Ok(out)
}

pub(super) fn experiment(text: &str) -> Result<String> {
    ensure!(text.len() < INPUT_LIMIT, "Lab limit is 96 KB.");
    python(text).map_err(bounded_error)
}

#[cfg(all(test, any(windows, target_os = "linux", target_os = "macos")))]
mod desktop_python_tests {
    use super::*;

    #[test]
    fn missing_runtime_never_selects_system_python() {
        let dir = tempfile::tempdir().unwrap();
        let error = wasi_python(dir.path(), "print(1)").unwrap_err();
        assert!(error.to_string().contains("Bundled Python missing"));
    }

    #[test]
    #[ignore = "set HP_TEST_WASI_DIR to the trusted packaged python directory"]
    fn isolated_python_limits_and_recovery() -> Result<()> {
        let dir = std::path::PathBuf::from(
            std::env::var_os("HP_TEST_WASI_DIR").context("missing fixture")?,
        )
        .canonicalize()?;
        let run = |code| wasi_python(&dir, code);
        assert_eq!(
            run(
                "import os, math\nassert not os.path.exists('python.wasm')\nassert 'HP_TEST_WASI_DIR' not in os.environ\nx = 3\nprint(math.factorial(x))"
            )?,
            "6\n"
        );
        assert!(
            run("print(x)")
                .unwrap_err()
                .to_string()
                .contains("NameError")
        );
        assert!(
            run("print('x' * 32767)")
                .unwrap_err()
                .to_string()
                .contains("Too much output")
        );
        assert!(
            run("while True: pass")
                .unwrap_err()
                .to_string()
                .contains("Time limit")
        );
        assert_eq!(run("print(42)")?, "42\n");
        Ok(())
    }
}
