use anyhow::{Result, bail};
use rusqlite::{Connection, TransactionBehavior};
use sha2::{Digest, Sha256};

fn code_hash(code: &str) -> String {
    let digest = Sha256::digest(code.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn validate_id(name: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        bail!("{name} must not be empty")
    }
    Ok(())
}

pub fn setup(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS guardian_invites (
            code_hash TEXT PRIMARY KEY,
            learner TEXT NOT NULL,
            expires_at INTEGER NOT NULL,
            used_at INTEGER
        );
        CREATE INDEX IF NOT EXISTS guardian_invites_learner
            ON guardian_invites(learner);
        CREATE TABLE IF NOT EXISTS guardian_links (
            learner TEXT NOT NULL,
            viewer TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            PRIMARY KEY (learner, viewer)
        );",
    )?;
    Ok(())
}

pub fn invite(db: &Connection, learner: &str, code: &str, now: i64) -> Result<()> {
    validate_id("learner", learner)?;
    validate_id("code", code)?;
    let tx = rusqlite::Transaction::new_unchecked(db, TransactionBehavior::Immediate)?;
    tx.execute(
        "DELETE FROM guardian_invites WHERE learner=?1 AND used_at IS NULL",
        [learner],
    )?;
    tx.execute(
        "INSERT INTO guardian_invites(code_hash,learner,expires_at) VALUES (?1,?2,?3)",
        (code_hash(code), learner, now + 600),
    )?;
    tx.commit()?;
    Ok(())
}

pub fn accept(db: &Connection, viewer: &str, code: &str, now: i64) -> Result<()> {
    validate_id("viewer", viewer)?;
    validate_id("code", code)?;
    let tx = rusqlite::Transaction::new_unchecked(db, TransactionBehavior::Immediate)?;
    let row = tx.query_row(
        "SELECT learner,expires_at,used_at FROM guardian_invites WHERE code_hash=?1",
        [code_hash(code)],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, Option<i64>>(2)?,
            ))
        },
    );
    let (learner, expires_at, used_at) = match row {
        Ok(row) => row,
        Err(rusqlite::Error::QueryReturnedNoRows) => bail!("invalid invitation"),
        Err(e) => return Err(e.into()),
    };
    if learner == viewer {
        bail!("viewer cannot be the learner")
    }
    if used_at.is_some() {
        bail!("invitation already used")
    }
    if expires_at <= now {
        bail!("invitation expired")
    }
    let changed = tx.execute(
        "UPDATE guardian_invites SET used_at=?1 WHERE code_hash=?2 AND used_at IS NULL",
        (now, code_hash(code)),
    )?;
    if changed != 1 {
        bail!("invitation already used")
    }
    tx.execute(
        "INSERT OR IGNORE INTO guardian_links(learner,viewer,created_at) VALUES (?1,?2,?3)",
        (learner, viewer, now),
    )?;
    tx.commit()?;
    Ok(())
}

pub fn revoke(db: &Connection, learner: &str, viewer: &str) -> Result<()> {
    validate_id("learner", learner)?;
    validate_id("viewer", viewer)?;
    let tx = rusqlite::Transaction::new_unchecked(db, TransactionBehavior::Immediate)?;
    tx.execute(
        "DELETE FROM guardian_links WHERE learner=?1 AND viewer=?2",
        [learner, viewer],
    )?;
    tx.execute(
        "DELETE FROM guardian_invites WHERE learner=?1 AND used_at IS NULL",
        [learner],
    )?;
    tx.commit()?;
    Ok(())
}

pub fn viewers(db: &Connection, learner: &str) -> Result<Vec<String>> {
    validate_id("learner", learner)?;
    let mut st =
        db.prepare("SELECT viewer FROM guardian_links WHERE learner=?1 ORDER BY viewer")?;
    Ok(st
        .query_map([learner], |r| r.get(0))?
        .collect::<std::result::Result<_, _>>()?)
}

pub fn learners(db: &Connection, viewer: &str) -> Result<Vec<String>> {
    validate_id("viewer", viewer)?;
    let mut st =
        db.prepare("SELECT learner FROM guardian_links WHERE viewer=?1 ORDER BY learner")?;
    Ok(st
        .query_map([viewer], |r| r.get(0))?
        .collect::<std::result::Result<_, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        db
    }

    #[test]
    fn expiry_reuse_isolation_and_revoke() {
        let db = db();
        invite(&db, "ada", "code-a", 1_000).unwrap();
        assert!(accept(&db, "gwen", "code-a", 1_600).is_err());
        assert!(accept(&db, "ada", "code-a", 1_200).is_err());
        accept(&db, "gwen", "code-a", 1_200).unwrap();
        assert!(accept(&db, "omar", "code-a", 1_201).is_err());
        assert_eq!(viewers(&db, "ada").unwrap(), vec!["gwen"]);
        assert_eq!(learners(&db, "gwen").unwrap(), vec!["ada"]);
        assert!(viewers(&db, "grace").unwrap().is_empty());
        assert!(learners(&db, "omar").unwrap().is_empty());

        invite(&db, "ada", "code-b", 1_300).unwrap();
        invite(&db, "ada", "code-c", 1_301).unwrap();
        assert!(accept(&db, "omar", "code-b", 1_302).is_err());
        accept(&db, "omar", "code-c", 1_302).unwrap();
        assert_eq!(viewers(&db, "ada").unwrap(), vec!["gwen", "omar"]);

        revoke(&db, "ada", "gwen").unwrap();
        assert_eq!(viewers(&db, "ada").unwrap(), vec!["omar"]);
        assert!(learners(&db, "gwen").unwrap().is_empty());
        invite(&db, "ada", "code-d", 1_400).unwrap();
        revoke(&db, "ada", "omar").unwrap();
        assert!(accept(&db, "gwen", "code-d", 1_401).is_err());
        assert!(viewers(&db, "ada").unwrap().is_empty());
    }
}
