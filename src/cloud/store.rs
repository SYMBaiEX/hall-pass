use crate::progress::Profile;
use anyhow::{Context, Result, bail, ensure};
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, OpenOptions},
    path::{Path, PathBuf},
    time::Duration,
};

const DB_FILE: &str = "cloud.sqlite3";
const SCHEMA_VERSION: i64 = 2;
const MAX_VALUE_BYTES: usize = 96 * 1024;
const MAX_BATCH_OPS: usize = 32;
const MAX_BATCH_BYTES: usize = 256 * 1024;
const REQUEST_ENVELOPE_BYTES: usize = 128;
const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// Load the durable local snapshot for an actor, if one has been saved.
pub fn load(dir: &Path, actor: &str) -> Result<Option<Profile>> {
    validate_actor(actor)?;
    if !database_exists(dir)? {
        return Ok(None);
    }
    let mut conn = connect(dir, false)?;
    migrate(&mut conn)?;
    harden_permissions(&database_path(dir))?;
    let snapshot = conn
        .query_row(
            "SELECT snapshot FROM profiles WHERE actor = ?",
            params![actor],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    snapshot
        .map(|json| serde_json::from_str(&json).context("decode stored cloud profile"))
        .transpose()
}

/// Persist a profile snapshot and newly generated operations in one durable transaction.
pub fn save(dir: &Path, actor: &str, profile: &Profile, ops: &[Value]) -> Result<()> {
    validate_actor(actor)?;
    validate_ops(ops)?;
    let snapshot = serde_json::to_string(profile)?;
    let now = now_ms();
    let mut conn = connect(dir, true)?;
    migrate(&mut conn)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute(
        "INSERT INTO sync_state(actor, cursor) VALUES(?, 0)
         ON CONFLICT(actor) DO NOTHING",
        params![actor],
    )?;
    tx.execute(
        "INSERT INTO profiles(actor, snapshot, updated_at) VALUES(?, ?, ?)
         ON CONFLICT(actor) DO UPDATE SET
           snapshot = excluded.snapshot,
           updated_at = excluded.updated_at",
        params![actor, snapshot, now],
    )?;
    for op in ops {
        let id = op_id(op)?;
        // Freeze the base before a request can leave this device. Later offline
        // saves build on earlier pending edits, even after closing the app.
        let body = if op["kind"] == "draft" {
            let key = op["key"].as_str().context("draft key")?;
            let explicit = op["value"].get("base").and_then(Value::as_str);
            let base = if let Some(base) = explicit.filter(|base| !base.is_empty()) {
                base.to_owned()
            } else {
                let previous: Option<String> = tx
                    .query_row(
                        "SELECT id FROM operations WHERE actor = ? AND status = 'pending'
                     AND json_extract(op,'$.kind')='draft' AND json_extract(op,'$.key')=?
                     ORDER BY seq DESC LIMIT 1",
                        params![actor, key],
                        |r| r.get(0),
                    )
                    .optional()?;
                match previous {
                    Some(id) => id,
                    None => tx
                        .query_row(
                            "SELECT revision FROM draft_heads WHERE actor=? AND lesson=?",
                            params![actor, key],
                            |r| r.get::<_, String>(0),
                        )
                        .optional()?
                        .unwrap_or_default(),
                }
            };
            let mut draft = op.clone();
            draft["value"]["base"] = Value::String(base);
            ensure!(
                serde_json::to_vec(&draft["value"])?.len() <= MAX_VALUE_BYTES,
                "cloud operation value exceeds 96 KiB after draft base resolution"
            );
            serde_json::to_string(&draft)?
        } else {
            serde_json::to_string(op)?
        };
        tx.execute(
            "INSERT INTO operations(actor, id, op, status, created_at)
             VALUES(?, ?, ?, 'pending', ?)",
            params![actor, id, body, now],
        )
        .with_context(|| format!("store cloud operation {id}; operation IDs must be unique"))?;
    }
    harden_permissions(&database_path(dir))?;
    tx.commit()?;
    Ok(())
}

/// Discover queues after sign-out, expiry or restart without loading another
/// account's drafts. Counts include operations beyond the first network batch.
pub fn pending_accounts(dir: &Path) -> Result<BTreeMap<String, usize>> {
    if !database_exists(dir)? {
        return Ok(BTreeMap::new());
    }
    let mut conn = connect(dir, false)?;
    migrate(&mut conn)?;
    harden_permissions(&database_path(dir))?;
    let mut statement = conn.prepare(
        "SELECT actor, COUNT(*) FROM operations
         WHERE status = 'pending' AND actor != 'local' GROUP BY actor",
    )?;
    let mut counts = BTreeMap::new();
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let actor: String = row.get(0)?;
        validate_actor(&actor)?;
        counts.insert(actor, row.get(1)?);
    }
    Ok(counts)
}

/// Return the last committed server cursor and pending operations in insertion order.
pub fn pending(dir: &Path, actor: &str) -> Result<(u64, Vec<Value>)> {
    validate_actor(actor)?;
    if !database_exists(dir)? {
        return Ok((0, Vec::new()));
    }
    let mut conn = connect(dir, false)?;
    migrate(&mut conn)?;
    harden_permissions(&database_path(dir))?;
    let cursor = cursor(&conn, actor)?;
    let mut stmt = conn.prepare(
        "SELECT op FROM operations
         WHERE actor = ? AND status = 'pending'
         ORDER BY seq",
    )?;
    let rows = stmt.query_map(params![actor], |row| row.get::<_, String>(0))?;
    let mut ops = Vec::new();
    let mut bytes = actor.len() + REQUEST_ENVELOPE_BYTES;
    for row in rows {
        if ops.len() == MAX_BATCH_OPS {
            break;
        }
        let body = row?;
        ensure!(
            actor.len() + REQUEST_ENVELOPE_BYTES + body.len() <= MAX_BATCH_BYTES,
            "stored cloud operation exceeds the sync batch limit"
        );
        if bytes + body.len() > MAX_BATCH_BYTES {
            break;
        }
        bytes += body.len();
        ops.push(serde_json::from_str(&body).context("decode pending cloud operation")?);
    }
    Ok((cursor, ops))
}

/// A learner-requested download contains only the active profile and outstanding
/// edits, including rejections and every pending page. No credential data.
pub fn export_account(dir: &Path, actor: &str, profile: &Profile) -> Result<String> {
    validate_actor(actor)?;
    let mut conn = connect(dir, false)?;
    migrate(&mut conn)?;
    let mut stmt = conn.prepare("SELECT op, status, reason FROM operations WHERE actor = ? AND status != 'acked' ORDER BY seq")?;
    let mut rows = stmt.query(params![actor])?;
    let mut edits = Vec::new();
    while let Some(row) = rows.next()? {
        let edit: Value = serde_json::from_str(&row.get::<_, String>(0)?)?;
        edits.push(serde_json::json!({"edit": edit, "status": row.get::<_, String>(1)?, "reason": row.get::<_, Option<String>>(2)?}));
    }
    Ok(serde_json::to_string_pretty(
        &serde_json::json!({"profile":profile,"edits":edits}),
    )?)
}

pub fn rejected_count(dir: &Path, actor: &str) -> Result<usize> {
    validate_actor(actor)?;
    if !database_exists(dir)? {
        return Ok(0);
    }
    let mut conn = connect(dir, false)?;
    migrate(&mut conn)?;
    Ok(conn.query_row(
        "SELECT count(*) FROM operations WHERE actor=? AND status='rejected'",
        params![actor],
        |row| row.get(0),
    )?)
}

/// Only called after signing out and confirming removal of one local cache.
pub fn clear_account(dir: &Path, actor: &str) -> Result<()> {
    validate_actor(actor)?;
    ensure!(
        actor != "local",
        "The local profile is separate from signed-in accounts."
    );
    if !database_exists(dir)? {
        return Ok(());
    }
    let mut conn = connect(dir, false)?;
    migrate(&mut conn)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let unfinished: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM operations WHERE actor=? AND status != 'acked')",
        params![actor],
        |row| row.get(0),
    )?;
    ensure!(
        !unfinished,
        "Resume this account to sync or export outstanding edits first."
    );
    if let Some(snapshot) = tx
        .query_row(
            "SELECT snapshot FROM profiles WHERE actor=?",
            params![actor],
            |row| row.get::<_, String>(0),
        )
        .optional()?
    {
        let profile: Profile = serde_json::from_str(&snapshot)?;
        ensure!(
            profile.draft_conflicts.is_empty() && profile.deferred_heads.is_empty(),
            "Resume this account and review its drafts first."
        );
    }
    tx.execute("DELETE FROM operations WHERE actor=?", params![actor])?;
    tx.execute("DELETE FROM profiles WHERE actor=?", params![actor])?;
    tx.execute("DELETE FROM sync_state WHERE actor=?", params![actor])?;
    tx.execute("DELETE FROM draft_heads WHERE actor=?", params![actor])?;
    tx.commit()?;
    Ok(())
}

/// Protect edits from every pending batch, including edits saved during the request.
/// The original reply still goes to commit so draft ancestry and the cursor advance.
pub fn replayable_changes(dir: &Path, actor: &str, reply: &Value) -> Result<Vec<Value>> {
    replay_plan(dir, actor, reply, &mut BTreeMap::new())
}

/// Keep withheld heads in the actor's snapshot. A later page can acknowledge
/// the last pending edit without repeating the winning text from an earlier page.
pub fn replay_profile(
    dir: &Path,
    actor: &str,
    current: &Profile,
    reply: &Value,
) -> Result<Profile> {
    let mut profile = current.clone();
    let changes = replay_plan(dir, actor, reply, &mut profile.deferred_heads)?;
    super::bridge::apply(&mut profile, &changes)?;
    if !profile.draft_choices.is_empty() {
        let result = CommitReply::parse(reply)?;
        profile.draft_choices.retain(|_, op| {
            !result.acked.contains(op) && !result.rejected.iter().any(|row| &row.id == op)
        });
    }
    for id in string_list(reply.get("resolvedConflictIds"), "resolvedConflictIds")? {
        profile.draft_choices.remove(&id);
        profile.draft_conflicts.remove(&id);
    }
    Ok(profile)
}

fn replay_plan(
    dir: &Path,
    actor: &str,
    reply: &Value,
    deferred: &mut BTreeMap<String, Value>,
) -> Result<Vec<Value>> {
    validate_actor(actor)?;
    let changes = reply["changes"]
        .as_array()
        .context("missing sync changes")?;
    let acked = CommitReply::parse(reply)?.acked;
    let mut conn = connect(dir, false)?;
    migrate(&mut conn)?;
    let mut stmt = conn.prepare(
        "SELECT id, json_extract(op,'$.kind'), json_extract(op,'$.key'), op
         FROM operations WHERE actor=? AND status='pending'",
    )?;
    let mut protected = BTreeSet::new();
    let mut rows = stmt.query(params![actor])?;
    let mut events = Vec::new();
    let mut winners = BTreeMap::new();
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        let kind: String = row.get(1)?;
        let key: String = row.get(2)?;
        if !acked.contains(&id) {
            if matches!(kind.as_str(), "pref" | "draft") {
                protected.insert((kind, key));
            }
        } else if kind == "draft"
            && let Some(results) = reply["draftResults"].as_array()
        {
            let result = results
                .iter()
                .find(|r| r["id"] == id)
                .context("missing draft acknowledgment")?;
            let head = result["headId"].as_str().context("missing draft head")?;
            winners.insert(key, head);
            let conflict = result["conflictId"]
                .as_str()
                .context("missing draft outcome")?;
            if !conflict.is_empty() {
                // The server may compact a conflict before the next page. Archive
                // our own payload before commit replaces it with a tombstone.
                let mut copy: Value = serde_json::from_str(&row.get::<_, String>(3)?)?;
                copy["kind"] = Value::from("conflict");
                copy["id"] = Value::from(conflict);
                events.push(copy);
            }
        }
    }
    for (key, event) in std::mem::take(deferred) {
        if protected.contains(&("draft".to_owned(), key.clone())) {
            deferred.insert(key, event);
        } else if winners.get(&key).is_none_or(|id| event["id"] == *id) {
            events.push(event);
        }
    }
    for op in changes {
        if let (Some(kind), Some(key)) = (op["kind"].as_str(), op["key"].as_str())
            && protected.contains(&(kind.to_owned(), key.to_owned()))
        {
            if kind == "draft" {
                deferred.insert(key.to_owned(), op.clone());
            }
        } else {
            events.push(op.clone());
        }
    }
    Ok(events)
}

/// Atomically record a server reply, the merged local snapshot, and the server cursor.
///
/// Acknowledged operations become compact tombstones so IDs cannot be replayed. Rejected
/// operations keep their full payloads and reasons locally; they are not sent again by
/// `pending`, preserving the user's edit evidence without poisoning future sync batches.
pub fn commit(dir: &Path, actor: &str, profile: &Profile, reply: &Value) -> Result<()> {
    validate_actor(actor)?;
    let changes = reply["changes"].as_array();
    let draft_results = reply["draftResults"].as_array();
    let reply = CommitReply::parse(reply)?;
    let snapshot = serde_json::to_string(profile)?;
    let now = now_ms();
    let mut conn = connect(dir, true)?;
    migrate(&mut conn)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let current = cursor(&tx, actor)?;
    ensure!(
        reply.cursor >= current,
        "server cursor moved backwards from {current} to {}",
        reply.cursor
    );
    for change in changes.into_iter().flatten() {
        // A conflict names a historical parent, not necessarily the current draft.
        if change["kind"] != "draft" {
            continue;
        }
        if let (Some(key), Some(id)) = (
            change["key"].as_str().filter(|key| valid_key(key)),
            change["id"].as_str().filter(|id| valid_op_id(id)),
        ) {
            tx.execute(
                "INSERT INTO draft_heads(actor, lesson, revision) VALUES(?,?,?)
                 ON CONFLICT(actor, lesson) DO UPDATE SET revision=excluded.revision",
                params![actor, key, id],
            )?;
        }
    }
    for id in &reply.acked {
        match operation_status(&tx, actor, id)? {
            Some(OperationStatus::Pending) => {
                // The acknowledgement can precede the draft's page. Remember
                // our own accepted head before discarding its payload. Never
                // adopt unseen text from a competing writer as our parent.
                if draft_results.is_some_and(|rows| {
                    rows.iter().any(|row| {
                        row["id"] == *id && row["headId"] == *id && row["conflictId"] == ""
                    })
                }) {
                    tx.execute(
                        "INSERT INTO draft_heads(actor, lesson, revision)
                         SELECT actor, json_extract(op,'$.key'), id FROM operations
                         WHERE actor=? AND id=? AND json_extract(op,'$.kind')='draft'
                         ON CONFLICT(actor, lesson) DO UPDATE SET revision=excluded.revision",
                        params![actor, id],
                    )?;
                }
                tx.execute(
                    "UPDATE operations
                     SET status = 'acked', op = NULL, reason = NULL, resolved_at = ?
                     WHERE actor = ? AND id = ?",
                    params![now, actor, id],
                )?;
            }
            Some(OperationStatus::Acked) => {}
            Some(OperationStatus::Rejected) => {
                bail!("server both rejected and acknowledged operation {id}")
            }
            None => bail!("server acknowledged unknown operation {id}"),
        }
    }
    for rejection in &reply.rejected {
        match operation_status(&tx, actor, &rejection.id)? {
            Some(OperationStatus::Pending) | Some(OperationStatus::Rejected) => {
                tx.execute(
                    "UPDATE operations
                     SET status = 'rejected', reason = ?, resolved_at = ?
                     WHERE actor = ? AND id = ?",
                    params![rejection.reason, now, actor, rejection.id],
                )?;
            }
            Some(OperationStatus::Acked) => {
                bail!(
                    "server both acknowledged and rejected operation {}",
                    rejection.id
                )
            }
            None => bail!("server rejected unknown operation {}", rejection.id),
        }
    }
    tx.execute(
        "INSERT INTO profiles(actor, snapshot, updated_at) VALUES(?, ?, ?)
         ON CONFLICT(actor) DO UPDATE SET
           snapshot = excluded.snapshot,
           updated_at = excluded.updated_at",
        params![actor, snapshot, now],
    )?;
    tx.execute(
        "INSERT INTO sync_state(actor, cursor) VALUES(?, ?)
         ON CONFLICT(actor) DO UPDATE SET cursor = excluded.cursor",
        params![actor, sql_cursor(reply.cursor)?],
    )?;
    harden_permissions(&database_path(dir))?;
    tx.commit()?;
    Ok(())
}

struct CommitReply {
    cursor: u64,
    acked: Vec<String>,
    rejected: Vec<Rejection>,
}

struct Rejection {
    id: String,
    reason: String,
}

impl CommitReply {
    fn parse(value: &Value) -> Result<Self> {
        let object = value
            .as_object()
            .context("sync reply must be a JSON object")?;
        let cursor = json_safe_integer(object.get("cursor"))
            .context("sync reply cursor must be a nonnegative safe integer")?;
        if let Some(changes) = object.get("changes") {
            ensure!(changes.is_array(), "sync reply changes must be an array");
        }
        if let Some(more) = object.get("more") {
            ensure!(more.is_boolean(), "sync reply more must be a boolean");
        }
        let acked = string_list(object.get("acked"), "acked")?;
        let mut rejected = Vec::new();
        if let Some(value) = object.get("rejected")
            && !value.is_null()
        {
            let rows = value
                .as_array()
                .context("sync reply rejected must be an array")?;
            for row in rows {
                let row = row.as_object().context("rejection must be an object")?;
                let id = row
                    .get("id")
                    .and_then(Value::as_str)
                    .context("rejection id must be a string")?;
                let reason = row
                    .get("reason")
                    .and_then(Value::as_str)
                    .context("rejection reason must be a string")?;
                rejected.push(Rejection {
                    id: id.to_owned(),
                    reason: reason.to_owned(),
                });
            }
        }
        let mut seen = BTreeSet::new();
        for id in &acked {
            ensure!(
                seen.insert(id.as_str()),
                "duplicate acknowledged operation {id}"
            );
        }
        for rejection in &rejected {
            ensure!(
                seen.insert(rejection.id.as_str()),
                "operation {} appears more than once in sync reply",
                rejection.id
            );
        }
        Ok(Self {
            cursor,
            acked,
            rejected,
        })
    }
}

fn string_list(value: Option<&Value>, name: &str) -> Result<Vec<String>> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    if value.is_null() {
        return Ok(Vec::new());
    }
    value
        .as_array()
        .with_context(|| format!("sync reply {name} must be an array"))?
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_owned)
                .with_context(|| format!("sync reply {name} entries must be strings"))
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OperationStatus {
    Pending,
    Acked,
    Rejected,
}

fn operation_status(conn: &Connection, actor: &str, id: &str) -> Result<Option<OperationStatus>> {
    conn.query_row(
        "SELECT status FROM operations WHERE actor = ? AND id = ?",
        params![actor, id],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|status| match status.as_str() {
        "pending" => Ok(OperationStatus::Pending),
        "acked" => Ok(OperationStatus::Acked),
        "rejected" => Ok(OperationStatus::Rejected),
        _ => bail!("unknown operation status {status}"),
    })
    .transpose()
}

fn cursor(conn: &Connection, actor: &str) -> Result<u64> {
    let cursor = conn
        .query_row(
            "SELECT cursor FROM sync_state WHERE actor = ?",
            params![actor],
            |row| row.get::<_, i64>(0),
        )
        .optional()?
        .unwrap_or(0);
    ensure!(cursor >= 0, "stored cloud cursor is negative");
    Ok(cursor as u64)
}

fn json_safe_integer(value: Option<&Value>) -> Option<u64> {
    let number = value?.as_f64()?;
    (number.is_finite()
        && number.fract() == 0.0
        && number >= 0.0
        && number <= MAX_SAFE_INTEGER as f64)
        .then_some(number as u64)
}

fn validate_actor(actor: &str) -> Result<()> {
    ensure!(
        actor == "local"
            || (actor.len() == 64
                && actor
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))),
        "actor must be 'local' or a lowercase 64-character hex string"
    );
    Ok(())
}

use super::valid_op_id;

fn valid_key(key: &str) -> bool {
    let mut bytes = key.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_alphanumeric())
        && key.len() <= 180
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_:.-".contains(&b))
}

fn required_value_string<'a>(
    object: &'a serde_json::Map<String, Value>,
    key: &str,
) -> Result<&'a str> {
    object
        .get(key)
        .and_then(Value::as_str)
        .with_context(|| format!("cloud operation value {key} must be a string"))
}

fn validate_ops(ops: &[Value]) -> Result<()> {
    let mut seen = BTreeSet::new();
    for op in ops {
        let object = op
            .as_object()
            .context("cloud operation must be a JSON object")?;
        ensure!(object.len() == 5, "cloud operation has unexpected fields");
        let id = object
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| valid_op_id(id))
            .context("cloud operation id must be random hex or a UUID")?;
        ensure!(seen.insert(id.to_owned()), "duplicate cloud operation {id}");
        let kind = object
            .get("kind")
            .and_then(Value::as_str)
            .context("cloud operation kind must be a string")?;
        let key = object
            .get("key")
            .and_then(Value::as_str)
            .filter(|key| valid_key(key))
            .context("cloud operation key is invalid")?;
        ensure!(
            json_safe_integer(object.get("at")).is_some(),
            "cloud operation at must be epoch milliseconds"
        );
        let value = object
            .get("value")
            .context("cloud operation must contain a value")?;
        ensure!(
            serde_json::to_vec(value)?.len() <= MAX_VALUE_BYTES,
            "cloud operation value exceeds 96 KiB"
        );
        match kind {
            "pass" | "review" => {
                let value = value.as_object().context("pass value must be an object")?;
                ensure!(value.len() == 2, "pass value has unexpected fields");
                required_value_string(value, "exerciseId")?;
                required_value_string(value, "revision")?;
            }
            "draft" => {
                let value = value.as_object().context("draft value must be an object")?;
                ensure!(
                    matches!(value.len(), 3 | 4)
                        || (value.len() == 5
                            && value.contains_key("base")
                            && value
                                .get("resolves")
                                .is_some_and(super::bridge::valid_resolutions)),
                    "draft value has unexpected fields"
                );
                required_value_string(value, "exerciseId")?;
                required_value_string(value, "revision")?;
                ensure!(
                    value.get("text").is_some_and(Value::is_string),
                    "draft text must be a string"
                );
                if let Some(base) = value.get("base") {
                    let base = base.as_str().context("draft base must be a string")?;
                    ensure!(
                        base.is_empty() || valid_op_id(base),
                        "draft base is invalid"
                    );
                }
            }
            "pref" => match key {
                "goal" => ensure!(
                    json_safe_integer(Some(value)).is_some_and(|goal| goal <= 7),
                    "goal preference must be 0 through 7"
                ),
                "large" => ensure!(value.is_boolean(), "large preference must be boolean"),
                _ => bail!("unknown preference key"),
            },
            "verified" => bail!("verified operations are server-only"),
            _ => bail!("unknown cloud operation kind"),
        }
        ensure!(
            serde_json::to_vec(op)?.len() <= MAX_BATCH_BYTES,
            "cloud operation exceeds the sync batch limit"
        );
    }
    Ok(())
}

fn op_id(op: &Value) -> Result<&str> {
    op.get("id")
        .and_then(Value::as_str)
        .context("cloud operation id must be a string")
}

fn connect(dir: &Path, create: bool) -> Result<Connection> {
    fs::create_dir_all(dir)?;
    restrict_directory(dir)?;
    let path = prepare_database_file(dir, create)?;
    let conn = if create {
        Connection::open(&path)?
    } else {
        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE)?
    };
    conn.busy_timeout(Duration::from_secs(5))?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = FULL;
         PRAGMA foreign_keys = ON;
         PRAGMA trusted_schema = OFF;
         PRAGMA wal_autocheckpoint = 1000;",
    )?;
    Ok(conn)
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    ensure!(
        version <= SCHEMA_VERSION,
        "cloud store schema version {version} is newer than this application"
    );
    if version == SCHEMA_VERSION {
        return Ok(());
    }
    let tx = conn.transaction()?;
    match version {
        0 | 1 => {
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS profiles(
                   actor TEXT PRIMARY KEY,
                   snapshot TEXT NOT NULL,
                   updated_at INTEGER NOT NULL
                 );
                 CREATE TABLE IF NOT EXISTS draft_heads(
                   actor TEXT NOT NULL,
                   lesson TEXT NOT NULL,
                   revision TEXT NOT NULL,
                   PRIMARY KEY(actor, lesson)
                 );
                 CREATE TABLE IF NOT EXISTS sync_state(
                   actor TEXT PRIMARY KEY,
                   cursor INTEGER NOT NULL DEFAULT 0 CHECK(cursor >= 0)
                 );
                 CREATE TABLE IF NOT EXISTS operations(
                   seq INTEGER PRIMARY KEY AUTOINCREMENT,
                   actor TEXT NOT NULL,
                   id TEXT NOT NULL,
                   op TEXT,
                   status TEXT NOT NULL CHECK(status IN ('pending', 'acked', 'rejected')),
                   reason TEXT,
                   created_at INTEGER NOT NULL,
                   resolved_at INTEGER,
                   UNIQUE(actor, id)
                 );
                 CREATE INDEX IF NOT EXISTS operations_pending
                   ON operations(actor, status, seq);",
            )?;
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        }
        _ => bail!("cloud store schema version {version} has no migration"),
    }
    tx.commit()?;
    Ok(())
}

fn database_path(dir: &Path) -> PathBuf {
    dir.join(DB_FILE)
}

fn database_exists(dir: &Path) -> Result<bool> {
    match fs::symlink_metadata(database_path(dir)) {
        Ok(metadata) => {
            ensure!(
                metadata.is_file() && !metadata.file_type().is_symlink(),
                "cloud database must be a regular file"
            );
            Ok(true)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn prepare_database_file(dir: &Path, create: bool) -> Result<PathBuf> {
    let path = database_path(dir);
    if database_exists(dir)? {
        check_sidecars(&path)?;
        return Ok(path);
    }
    ensure!(create, "cloud database does not exist");
    match OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(_) => {
            restrict_file(&path)?;
            sync_directory(dir)?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            ensure!(
                database_exists(dir)?,
                "cloud database must be a regular file"
            );
        }
        Err(error) => return Err(error.into()),
    }
    Ok(path)
}

fn check_sidecars(path: &Path) -> Result<()> {
    for suffix in ["-wal", "-shm"] {
        let mut sidecar = path.as_os_str().to_os_string();
        sidecar.push(suffix);
        let sidecar = PathBuf::from(sidecar);
        match fs::symlink_metadata(&sidecar) {
            Ok(metadata) => ensure!(
                metadata.is_file() && !metadata.file_type().is_symlink(),
                "cloud database sidecar must be a regular file"
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

fn harden_permissions(path: &Path) -> Result<()> {
    restrict_file(path)?;
    for suffix in ["-wal", "-shm"] {
        let mut sidecar = path.as_os_str().to_os_string();
        sidecar.push(suffix);
        let sidecar = PathBuf::from(sidecar);
        match fs::symlink_metadata(&sidecar) {
            Ok(_) => {
                restrict_file(&sidecar)?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

#[cfg(unix)]
fn restrict_file(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = fs::symlink_metadata(path)?;
    ensure!(
        metadata.is_file() && !metadata.file_type().is_symlink(),
        "cloud database must be a regular file"
    );
    let mut permissions = metadata.permissions();
    permissions.set_mode(0o600);
    fs::set_permissions(path, permissions)?;
    Ok(())
}

#[cfg(not(unix))]
fn restrict_file(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    ensure!(
        metadata.is_file() && !metadata.file_type().is_symlink(),
        "cloud database must be a regular file"
    );
    Ok(())
}

#[cfg(unix)]
fn restrict_directory(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = fs::symlink_metadata(path)?;
    ensure!(
        metadata.is_dir() && !metadata.file_type().is_symlink(),
        "cloud database directory must be a real directory"
    );
    let mut permissions = metadata.permissions();
    permissions.set_mode(0o700);
    fs::set_permissions(path, permissions)?;
    Ok(())
}

#[cfg(not(unix))]
fn restrict_directory(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    ensure!(
        metadata.is_dir() && !metadata.file_type().is_symlink(),
        "cloud database directory must be a real directory"
    );
    Ok(())
}

#[cfg(unix)]
fn sync_directory(dir: &Path) -> Result<()> {
    fs::File::open(dir)?.sync_all()?;
    Ok(())
}

#[cfg(not(unix))]
fn sync_directory(_: &Path) -> Result<()> {
    Ok(())
}

fn sql_cursor(cursor: u64) -> Result<i64> {
    i64::try_from(cursor).context("server cursor exceeds SQLite integer range")
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(i64::MAX as u128) as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::{Connection, params};
    use serde_json::json;

    fn op(id: &str) -> Value {
        json!({
            "id": id,
            "kind": "pref",
            "key": "goal",
            "value": 3,
            "at": 1_700_000_000_000_u64,
        })
    }

    fn draft(id: &str, text: &str) -> Value {
        json!({
            "id": id,
            "kind": "draft",
            "key": "lesson-1",
            "value": {
                "text": text,
                "exerciseId": "exercise-1",
                "revision": "revision-1",
            },
            "at": 1_700_000_000_000_u64,
        })
    }

    fn actor() -> String {
        "a".repeat(64)
    }

    const ID_A: &str = "aa01aa01aa01aa01aa01aa01aa01aa01";
    const ID_B: &str = "bb02bb02bb02bb02bb02bb02bb02bb02";
    const ID_C: &str = "cc03cc03cc03cc03cc03cc03cc03cc03";
    const ID_D: &str = "dd04dd04dd04dd04dd04dd04dd04dd04";

    #[test]
    fn switching_profiles_does_not_drain_or_copy_another_queue() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let original = actor();
        let other = "b".repeat(64);
        assert!(pending_accounts(dir).unwrap().is_empty());
        let changes = (0..40)
            .map(|i| draft(&format!("{i:032x}"), "offline"))
            .collect::<Vec<_>>();
        save(dir, &original, &Profile::default(), &changes).unwrap();
        let saved = pending(dir, &original).unwrap();
        assert_eq!(saved.1.len(), MAX_BATCH_OPS);
        save(dir, &other, &Profile::default(), &[op(ID_A)]).unwrap();
        assert_eq!(pending_accounts(dir).unwrap()[&original], 40);
        assert_eq!(pending(dir, &other).unwrap().1, vec![op(ID_A)]);
        commit(
            dir,
            &other,
            &Profile::default(),
            &json!({
                "acked":[ID_A], "changes":[], "cursor":1, "rejected":[], "more":false
            }),
        )
        .unwrap();
        assert_eq!(pending(dir, &original).unwrap(), saved);
        assert_eq!(
            pending_accounts(dir).unwrap(),
            BTreeMap::from([(original, 40)])
        );
    }

    #[test]
    fn rejects_invalid_actor() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load(dir.path(), "bad actor").is_err());
        assert!(load(dir.path(), &"A".repeat(64)).is_err());
        assert!(load(dir.path(), "local").unwrap().is_none());
    }

    #[test]
    fn saves_snapshot_and_pending_ops_atomically() {
        let dir = tempfile::tempdir().unwrap();
        let actor = actor();
        let profile = Profile {
            name: "Learner".into(),
            weekly_goal: 5,
            ..Default::default()
        };
        save(dir.path(), &actor, &profile, &[op(ID_A), op(ID_B)]).unwrap();

        assert_eq!(load(dir.path(), &actor).unwrap().unwrap().weekly_goal, 5);
        let (cursor, pending) = pending(dir.path(), &actor).unwrap();
        assert_eq!(cursor, 0);
        assert_eq!(pending, vec![op(ID_A), op(ID_B)]);

        let other = "b".repeat(64);
        assert!(load(dir.path(), &other).unwrap().is_none());
        assert_eq!(super::pending(dir.path(), &other).unwrap(), (0, vec![]));
    }

    #[test]
    fn server_only_ops_are_rejected_before_persistence() {
        let dir = tempfile::tempdir().unwrap();
        let actor = actor();
        let mut verified = op(ID_A);
        verified["kind"] = json!("verified");
        assert!(save(dir.path(), &actor, &Profile::default(), &[verified]).is_err());
        assert!(load(dir.path(), &actor).unwrap().is_none());
        assert_eq!(pending(dir.path(), &actor).unwrap(), (0, vec![]));
    }

    #[test]
    fn draft_bases_chain_pending_edits_and_committed_heads() {
        let dir = tempfile::tempdir().unwrap();
        let actor = actor();
        let profile = Profile::default();
        save(dir.path(), &actor, &profile, &[draft(ID_A, "one")]).unwrap();
        save(dir.path(), &actor, &profile, &[draft(ID_B, "two")]).unwrap();
        let (_, ops) = pending(dir.path(), &actor).unwrap();
        assert_eq!(ops[0]["value"]["base"], "");
        assert_eq!(ops[1]["value"]["base"], ID_A);

        commit(
            dir.path(),
            &actor,
            &profile,
            &json!({
                "cursor": 2,
                "changes": ops,
                "acked": [ID_A, ID_B],
                "rejected": [],
                "more": false,
            }),
        )
        .unwrap();
        save(dir.path(), &actor, &profile, &[draft(ID_C, "three")]).unwrap();
        let (_, ops) = pending(dir.path(), &actor).unwrap();
        assert_eq!(ops[0]["value"]["base"], ID_B);

        let mut explicit = draft(ID_D, "branch");
        explicit["value"]["base"] = json!(ID_A);
        save(dir.path(), &actor, &profile, &[explicit]).unwrap();
        let (_, ops) = pending(dir.path(), &actor).unwrap();
        assert_eq!(ops[1]["value"]["base"], ID_A);
    }

    #[test]
    fn acknowledged_draft_is_the_next_parent_before_its_echo_arrives() {
        let dir = tempfile::tempdir().unwrap();
        let actor = actor();
        let profile = Profile::default();
        save(dir.path(), &actor, &profile, &[draft(ID_A, "one")]).unwrap();
        // A large backlog can push the accepted draft onto a later page.
        let page = json!({
            "cursor": 1, "changes": [op(ID_B)], "more": true,
            "acked": [ID_A], "rejected": [],
            "draftResults": [{"id": ID_A, "headId": ID_A, "conflictId": ""}]
        });
        commit(dir.path(), &actor, &profile, &page).unwrap();
        let reopened = load(dir.path(), &actor).unwrap().unwrap();
        save(dir.path(), &actor, &reopened, &[draft(ID_C, "two")]).unwrap();
        let (cursor, queue) = pending(dir.path(), &actor).unwrap();
        assert_eq!(cursor, 1);
        assert_eq!(queue[0]["value"]["base"], ID_A);
    }

    #[test]
    fn duplicate_ops_roll_back_snapshot_and_outbox() {
        let dir = tempfile::tempdir().unwrap();
        let actor = actor();
        let before = Profile {
            weekly_goal: 2,
            ..Default::default()
        };
        save(dir.path(), &actor, &before, &[op(ID_A)]).unwrap();
        let mut after = before.clone();
        after.weekly_goal = 6;
        let result = save(dir.path(), &actor, &after, &[op(ID_A)]);
        assert!(result.is_err());
        assert_eq!(load(dir.path(), &actor).unwrap().unwrap().weekly_goal, 2);
        assert_eq!(pending(dir.path(), &actor).unwrap(), (0, vec![op(ID_A)]));
    }

    #[test]
    fn pending_returns_one_transport_batch_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let actor = actor();
        let ops = (0..33)
            .map(|index| op(&format!("{index:032x}")))
            .collect::<Vec<_>>();
        save(dir.path(), &actor, &Profile::default(), &ops).unwrap();
        let (_, batch) = pending(dir.path(), &actor).unwrap();
        assert_eq!(batch.as_slice(), &ops[..32]);
        let acked = ops[..32]
            .iter()
            .map(|op| op["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        commit(
            dir.path(),
            &actor,
            &Profile::default(),
            &json!({"cursor": 1, "acked": acked, "rejected": []}),
        )
        .unwrap();
        assert_eq!(
            pending(dir.path(), &actor).unwrap().1.as_slice(),
            &ops[32..]
        );
    }

    #[test]
    fn pending_caps_oversized_batches_before_transport() {
        let dir = tempfile::tempdir().unwrap();
        let actor = actor();
        let text = "x".repeat(95_000);
        let ops = [draft(ID_A, &text), draft(ID_B, &text), draft(ID_C, &text)];
        save(dir.path(), &actor, &Profile::default(), &ops).unwrap();
        let (_, batch) = pending(dir.path(), &actor).unwrap();
        assert_eq!(batch.len(), 2);
    }

    #[test]
    fn commit_acks_rejections_and_cursor_atomically() {
        let dir = tempfile::tempdir().unwrap();
        let actor = actor();
        let profile = Profile::default();
        save(
            dir.path(),
            &actor,
            &profile,
            &[op(ID_A), op(ID_B), op(ID_C)],
        )
        .unwrap();
        let reply = json!({
            "cursor": 7,
            "changes": [],
            "acked": [ID_A],
            "rejected": [{"id": ID_B, "reason": "stale base"}],
            "more": false,
        });
        commit(dir.path(), &actor, &profile, &reply).unwrap();
        commit(dir.path(), &actor, &profile, &reply).unwrap();

        let (cursor, pending) = pending(dir.path(), &actor).unwrap();
        assert_eq!(cursor, 7);
        assert_eq!(pending, vec![op(ID_C)]);

        let conn = Connection::open(database_path(dir.path())).unwrap();
        let rejected: String = conn
            .query_row(
                "SELECT reason FROM operations
                 WHERE actor = ? AND id = ? AND status = 'rejected'",
                params![actor, ID_B],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(rejected, "stale base");
        let rejected_op: String = conn
            .query_row(
                "SELECT op FROM operations WHERE actor = ? AND id = ?",
                params![actor, ID_B],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&rejected_op).unwrap(),
            op(ID_B)
        );
        let acked_op: Option<String> = conn
            .query_row(
                "SELECT op FROM operations
                 WHERE actor = ? AND id = ? AND status = 'acked'",
                params![actor, ID_A],
                |row| row.get(0),
            )
            .unwrap();
        assert!(acked_op.is_none());
        assert!(save(dir.path(), &actor, &profile, &[op(ID_A)]).is_err());
    }

    #[test]
    fn invalid_commit_leaves_prior_state_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let actor = actor();
        let before = Profile {
            weekly_goal: 2,
            ..Default::default()
        };
        save(dir.path(), &actor, &before, &[op(ID_A)]).unwrap();
        let mut after = before.clone();
        after.weekly_goal = 6;
        let reply = json!({"cursor": 3, "acked": ["missing"]});
        assert!(commit(dir.path(), &actor, &after, &reply).is_err());
        assert_eq!(load(dir.path(), &actor).unwrap().unwrap().weekly_goal, 2);
        assert_eq!(pending(dir.path(), &actor).unwrap(), (0, vec![op(ID_A)]));
    }

    #[test]
    fn cursor_cannot_regress() {
        let dir = tempfile::tempdir().unwrap();
        let actor = actor();
        let profile = Profile::default();
        save(dir.path(), &actor, &profile, &[]).unwrap();
        commit(
            dir.path(),
            &actor,
            &profile,
            &json!({"cursor": 4, "acked": [], "rejected": []}),
        )
        .unwrap();
        assert!(
            commit(
                dir.path(),
                &actor,
                &profile,
                &json!({"cursor": 3, "acked": [], "rejected": []}),
            )
            .is_err()
        );
        assert_eq!(pending(dir.path(), &actor).unwrap().0, 4);
    }

    #[test]
    fn newer_schema_fails_closed() {
        let dir = tempfile::tempdir().unwrap();
        let conn = Connection::open(database_path(dir.path())).unwrap();
        conn.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        drop(conn);
        assert!(load(dir.path(), &actor()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn database_files_are_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("cloud");
        fs::create_dir(&dir).unwrap();
        let actor = actor();
        save(&dir, &actor, &Profile::default(), &[op(ID_A)]).unwrap();
        let mode = fs::metadata(database_path(&dir))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
        let mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
    }
}
