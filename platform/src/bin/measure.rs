//! Exercise the pilot's real record reads and compare-and-swap path on disposable data.
#[path = "../practice.rs"]
mod practice;
use anyhow::{Result, ensure};
use rusqlite::Connection;
use serde_json::json;
use std::{
    path::Path,
    sync::Barrier,
    thread,
    time::{Duration, Instant},
};

fn open(path: &Path) -> Result<Connection> {
    let db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(5))?;
    db.execute_batch("PRAGMA synchronous=FULL;")?;
    Ok(db)
}
fn measure(path: &Path) -> Result<()> {
    const THREADS: usize = 32;
    const PER: usize = 6250;
    let mut db = open(path)?;
    db.execute_batch("PRAGMA journal_mode=WAL;")?;
    practice::setup(&db)?;
    let text = "x".repeat(512);
    let tx = db.transaction()?;
    {
        let mut insert = tx.prepare("INSERT INTO items VALUES (?,'note',?,1,?)")?;
        let body = json!(text).to_string();
        for i in 0..5000 {
            let owner = i.to_string();
            for j in 0..50 {
                insert.execute((&owner, j.to_string(), &body))?;
            }
        }
    }
    tx.commit()?;
    db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
    let gate = tokio::sync::Mutex::new(());
    let gated = std::env::args().nth(1).as_deref() != Some("--direct");
    let barrier = Barrier::new(THREADS + 1);
    let conns = (0..THREADS)
        .map(|_| open(path))
        .collect::<Result<Vec<_>>>()?;
    let (elapsed, runs) = thread::scope(|scope| {
        let workers:Vec<_>=conns.into_iter().enumerate().map(|(i,mut db)|{
            let barrier=&barrier;
            let gate=&gate;
            let text=&text;
            scope.spawn(move||{
                let mut times=[Vec::new(),Vec::new()];
                let mut failures=0;
                barrier.wait();
                for j in 0..PER{
                    let k=j*THREADS+i;
                    let user=(k%5000).to_string();
                    let writing=(j+i)%10==0;
                    let t=Instant::now();
                    let ok=if writing{
                        let _permit=gated.then(||gate.blocking_lock());
                        let v=json!({"kind":"note","key":(k/5000).to_string(),"body":format!("{text}{k}"),"base":1,"token":format!("measure-{k:06}")});
                        matches!(practice::put(&mut db,&user,&v),Ok(Some(2)))
                    }else{
                        practice::list(&db,&user).is_ok_and(|x|x.as_array().is_some_and(|a|a.len()==50))
                    };
                    if ok{times[usize::from(writing)].push(t.elapsed().as_secs_f64()*1000.0)}
                    else{failures+=1;}
                }
                (times,failures)
            })
        }).collect();
        let start = Instant::now();
        barrier.wait();
        let runs = workers
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<_>>();
        (start.elapsed(), runs)
    });
    let errors: usize = runs.iter().map(|v| v.1).sum();
    for (i, label) in ["Read", "Write"].iter().enumerate() {
        let mut times = runs
            .iter()
            .flat_map(|run| run.0[i].iter().copied())
            .collect::<Vec<_>>();
        times.sort_by(f64::total_cmp);
        if times.is_empty() {
            continue;
        }
        let p = |n: usize| times[(times.len() * n).div_ceil(100) - 1];
        println!(
            "{label} {} ok · ms p50 {:.2} p95 {:.2} p99 {:.2} max {:.2}",
            times.len(),
            p(50),
            p(95),
            p(99),
            p(100)
        );
    }
    println!(
        "5,000 accounts × 50 notes · 32 threads · {errors} errors · {:.2}s · {:.0} ops/s",
        elapsed.as_secs_f64(),
        (THREADS * PER - errors) as f64 / elapsed.as_secs_f64()
    );
    ensure!(errors == 0);
    Ok(())
}
fn main() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("hp-measure-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let result = measure(&dir.join("bench.db"));
    std::fs::remove_dir_all(dir)?;
    result
}
