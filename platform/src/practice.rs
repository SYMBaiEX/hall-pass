//! One revision per learner and field. Keep deletions as tombstones and make retries idempotent.
use anyhow::{Result, ensure};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub fn setup(db: &Connection) -> Result<()> {
    db.execute_batch("
    CREATE TABLE IF NOT EXISTS items(owner TEXT,kind TEXT,key TEXT,revision INTEGER NOT NULL,body TEXT,
      PRIMARY KEY(owner,kind,key));
    CREATE TABLE IF NOT EXISTS receipts(owner TEXT,token TEXT,digest BLOB,revision INTEGER NOT NULL,
      PRIMARY KEY(owner,token));")?;
    Ok(())
}
pub fn list(db: &Connection, owner: &str) -> Result<Value> {
    let mut stmt =
        db.prepare("SELECT kind,key,revision,body FROM items WHERE owner=? ORDER BY kind,key")?;
    let mut data = Vec::new();
    let mut rows = stmt.query([owner])?;
    while let Some(row) = rows.next()? {
        let body: Value = serde_json::from_str(&row.get::<_, String>(3)?)?;
        data.push(json!({"kind":row.get::<_,String>(0)?,"key":row.get::<_,String>(1)?,"revision":row.get::<_,i64>(2)?,"body":body}));
    }
    Ok(Value::Array(data))
}

pub fn put(db: &mut Connection, owner: &str, v: &Value) -> Result<Option<i64>> {
    let kind = v["kind"].as_str().unwrap_or_default();
    let key = v["key"].as_str().unwrap_or_default();
    let token = v["token"].as_str().unwrap_or_default();
    let base = v["base"]
        .as_u64()
        .filter(|n| *n < i64::MAX as u64)
        .ok_or(anyhow::anyhow!("base"))? as i64;
    let body = v.get("body").ok_or(anyhow::anyhow!("body"))?;
    ensure!(
        (12..=80).contains(&token.len())
            && (1..=180).contains(&key.len())
            && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    );
    ensure!(match kind {
        "plan" | "medals" | "reading" | "resume" => key == "study",
        "draft" | "progress" | "bookmark" | "note" => true,
        _ => false,
    });
    ensure!(
        body.is_null()
            || match kind {
                "note" | "resume" => body.is_string(),
                "bookmark" | "reading" => body.is_boolean(),
                "medals" => body.as_u64().is_some_and(|n| n <= 1000),
                "plan" =>
                    body["goal"].as_u64().is_some_and(|n| (1..=7).contains(&n))
                        && body["path"].is_string()
                        && matches!(body["minutes"].as_u64(), Some(10 | 20 | 30))
                        && matches!(body["level"].as_str(), Some("new" | "familiar")),
                "draft" =>
                    body["exerciseId"].is_string()
                        && body["text"].is_string()
                        && body["revision"].is_string(),
                "progress" =>
                    body["revision"].is_string()
                        && matches!(
                            body["status"].as_str(),
                            Some("checked" | "self-reviewed" | "practiced" | "retry")
                        ),
                _ => false,
            }
    );
    let text = body.to_string();
    ensure!(text.len() <= 96 * 1024);
    let digest = Sha256::digest(v.to_string()).to_vec();
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some((prior, revision)) = tx
        .query_row(
            "SELECT digest,revision FROM receipts WHERE owner=? AND token=?",
            (owner, token),
            |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, i64>(1)?)),
        )
        .optional()?
    {
        return Ok((prior == digest).then_some(revision));
    }
    let current = tx
        .query_row(
            "SELECT revision FROM items WHERE owner=? AND kind=? AND key=?",
            (owner, kind, key),
            |r| r.get::<_, i64>(0),
        )
        .optional()?
        .unwrap_or_default();
    if current != base {
        return Ok(None);
    }
    tx.execute("INSERT INTO items VALUES (?,?,?,?,?) ON CONFLICT(owner,kind,key) DO UPDATE SET body=excluded.body,revision=excluded.revision",(owner,kind,key,base+1,text))?;
    tx.execute(
        "INSERT INTO receipts VALUES(?,?,?,?)",
        (owner, token, digest, base + 1),
    )?;
    tx.commit()?;
    Ok(Some(base + 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_conflict_delete_and_isolation() -> Result<()> {
        let mut db = Connection::open_in_memory()?;
        setup(&db)?;
        let mut v =
            json!({"kind":"note","key":"lesson","base":0,"body":"alpha","token":"123456789012"});
        assert_eq!(put(&mut db, "a", &v)?, Some(1));
        assert_eq!(put(&mut db, "a", &v)?, Some(1));
        v["body"] = json!("beta");
        assert_eq!(put(&mut db, "a", &v)?, None);
        assert_eq!(put(&mut db, "b", &v)?, Some(1));
        v["token"] = json!("222222222222");
        assert_eq!(put(&mut db, "a", &v)?, None);
        v["base"] = json!(1);
        v["body"] = Value::Null;
        assert_eq!(put(&mut db, "a", &v)?, Some(2));
        v["token"] = json!("333333333333");
        v["body"] = json!("stale");
        assert_eq!(put(&mut db, "a", &v)?, None);
        assert!(list(&db, "a")?[0]["body"].is_null());
        assert_eq!(list(&db, "b")?[0]["body"], "beta");
        v["kind"] = json!("certificate");
        assert!(put(&mut db, "a", &v).is_err());
        Ok(())
    }
}
