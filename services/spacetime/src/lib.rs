mod recovery;

use sha3::{Digest, Sha3_256};
use spacetimedb::{Identity, ReducerContext, Table};

#[spacetimedb::table(accessor = gateway_owner, private)]
pub struct GatewayOwner {
    #[primary_key]
    pub id: u64,
    pub owner: Identity,
}

#[spacetimedb::table(accessor = cas_record, private, index(accessor = by_key, btree(columns = [record_key, version])))]
pub struct CasRecord {
    #[primary_key]
    pub record_key: String,
    pub version: u64,
    pub value: String,
    pub owner: Identity,
}

#[spacetimedb::reducer(init)]
pub fn init(ctx: &ReducerContext) -> Result<(), String> {
    ctx.db
        .gateway_owner()
        .try_insert(GatewayOwner {
            id: 0,
            owner: ctx.sender(),
        })
        .map_err(|_| "gateway owner is already initialized".to_string())?;
    Ok(())
}

fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 180
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'_' | b'-'))
}

// The portal may only call record operations. Its identity cannot publish a
// module, grant access or query private tables directly.
#[spacetimedb::table(accessor = portal_grant, private)]
pub struct PortalGrant {
    #[primary_key]
    pub id: u64,
    pub delegate: Identity,
}

#[spacetimedb::reducer]
pub fn set_portal(ctx: &ReducerContext, delegate: Identity) -> Result<(), String> {
    if ctx.db.gateway_owner().id().find(0).map(|r| r.owner) != Some(ctx.sender()) {
        return Err("publisher only".into());
    }
    ctx.db.portal_grant().id().delete(0);
    if delegate != ctx.sender() {
        ctx.db
            .portal_grant()
            .insert(PortalGrant { id: 0, delegate });
    }
    Ok(())
}

// Every learner record uses the same ownership rule on reads and writes.
// Only the publisher may access these rows outside an active learner session.
fn learner_key(key: &str) -> Option<&str> {
    match key.split_once(':') {
        Some(("profile" | "sync" | "assessment", actor)) => Some(actor),
        _ => None,
    }
}

fn read_record(ctx: &ReducerContext, key: &str) -> String {
    match ctx.db.cas_record().record_key().find(key.to_owned()) {
        None => "null".into(),
        Some(r) => format!("[{},{}]", r.version, r.value),
    }
}

#[spacetimedb::procedure]
pub fn hp_get(ctx: &mut spacetimedb::ProcedureContext, key: String) -> String {
    ctx.with_tx(|tx| {
        let Ok(owner) = require_gateway(tx) else {
            return "denied".into();
        };
        if !valid_key(&key) || (learner_key(&key).is_some() && owner != tx.sender()) {
            return "denied".into();
        }
        read_record(tx, &key)
    })
}

#[spacetimedb::procedure]
pub fn hp_actor_get(
    ctx: &mut spacetimedb::ProcedureContext,
    session_key: String,
    key: String,
) -> String {
    ctx.with_tx(|tx| {
        let Ok(account) = active_actor(tx, session_key.clone()) else {
            return "inactive session".into();
        };
        if learner_key(&key) != Some(account.actor.as_str()) {
            return "actor mismatch".into();
        }
        read_record(tx, &key)
    })
}

fn require_gateway(ctx: &ReducerContext) -> Result<Identity, String> {
    let sender = ctx.sender();
    let owner = ctx.db.gateway_owner().id().find(0).map(|row| row.owner);
    if owner != Some(sender)
        && ctx.db.portal_grant().id().find(0).map(|r| r.delegate) != Some(sender)
    {
        return Err("gateway owner only".to_string());
    }
    owner.ok_or_else(|| "uninitialized".into())
}

// Materialize expiry and grant ownership in the same transaction as the
// record. Never walk a learner's study history to find expired credentials.
#[spacetimedb::table(accessor = retention, private)]
pub struct Retention {
    #[primary_key]
    pub key: String,
    #[index(btree)]
    pub due: u64,
    #[index(btree)]
    pub actor: String,
}

#[spacetimedb::table(accessor = retention_cursor, private)]
pub struct RetentionCursor {
    #[primary_key]
    pub id: u8,
    pub after: String,
    pub done: bool,
}

fn now_ms(ctx: &ReducerContext) -> u64 {
    (ctx.timestamp.to_micros_since_unix_epoch() / 1000).max(0) as u64
}

fn index_record(ctx: &ReducerContext, key: &str, data: &serde_json::Value) {
    let (due, actor) = match key.split(':').next().unwrap_or_default() {
        "session" => (data["expiresAt"].as_u64(), data["actor"].as_str()),
        "auth" => (
            data["expiresAt"].as_u64(),
            data["identity"]["actor"].as_str(),
        ),
        "access-limit" => (data["expiresAt"].as_u64(), None),
        "access-request" => (
            data["at"]
                .as_u64()
                .map(|at| at.saturating_add(90 * 86400000)),
            None,
        ),
        "mail-limit" | "login-limit" | "code-limit" => (data["until"].as_u64(), None),
        "password" => (data["challenge"]["expiresAt"].as_u64(), None),
        _ => return,
    };
    let index = ctx.db.retention();
    index.key().delete(key.to_owned());
    if let Some(due) = due {
        index.insert(Retention {
            key: key.to_owned(),
            due,
            actor: actor.unwrap_or_default().to_owned(),
        });
    }
}

fn remove(ctx: &ReducerContext, key: String) {
    ctx.db.retention().key().delete(key.clone());
    ctx.db.cas_record().record_key().delete(key);
}

const SWEEP: usize = 16;

// The secondary index also covers records created before this module was
// published. Backfill just once, in restartable pages, avoiding a large init.
fn backfill(ctx: &ReducerContext) {
    let cursor = ctx.db.retention_cursor();
    let state = cursor.id().find(0);
    if state.as_ref().is_some_and(|c| c.done) {
        return;
    }
    let mut after = state.map(|c| c.after).unwrap_or_default();
    let mut count = 0;
    // Every valid key character sorts after '!'. Start strictly beyond
    // the last key, including any longer keys sharing that prefix.
    let start = format!("{after}!");
    for row in ctx
        .db
        .cas_record()
        .by_key()
        .filter(start.as_str()..)
        .take(SWEEP)
    {
        after = row.record_key;
        count += 1;
        if !after.starts_with("sync:")
            && let Ok(json) = serde_json::from_str(&row.value)
        {
            index_record(ctx, &after, &json);
        }
    }
    cursor.id().delete(0);
    let done = count < SWEEP;
    if done {
        after.clear();
    }
    cursor.insert(RetentionCursor { id: 0, after, done });
}

// Keep draining past logical expiry even during idle periods. Stop the
// schedule when no records or migration pages remain.
#[spacetimedb::table(accessor = retention_job, private, scheduled(sweep_expired))]
pub struct RetentionJob {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: spacetimedb::ScheduleAt,
}

#[spacetimedb::reducer]
pub fn sweep_expired(ctx: &ReducerContext, _job: RetentionJob) -> Result<(), String> {
    if ctx.sender() != ctx.database_identity() {
        return Err("scheduled only".into());
    }
    backfill(ctx);
    cleanup(ctx);
    Ok(())
}

fn cleanup(ctx: &ReducerContext) {
    let index = ctx.db.retention();
    let expired: Vec<_> = index.due().filter(..=now_ms(ctx)).take(SWEEP).collect();
    for item in expired {
        index.key().delete(item.key.clone());
        let records = ctx.db.cas_record();
        if item.key.starts_with("password:") {
            let Some(mut row) = records.record_key().find(item.key.clone()) else {
                continue;
            };
            let Ok(mut data) = serde_json::from_str::<serde_json::Value>(&row.value) else {
                continue;
            };
            // Expiry removes the reset proof, never the verified account.
            if data["hash"].is_string() || data["recoveryRequired"] == true {
                if let Some(fields) = data.as_object_mut() {
                    fields.remove("challenge");
                    row.value = data.to_string();
                    row.version += 1;
                    records.record_key().update(row);
                }
                continue;
            }
        }
        records.record_key().delete(item.key);
    }
    let jobs = ctx.db.retention_job();
    let pending = index.count() > 0
        || ctx
            .db
            .retention_cursor()
            .id()
            .find(0)
            .is_some_and(|cursor| !cursor.done);
    match (pending, jobs.count()) {
        (true, 0) => {
            jobs.insert(RetentionJob {
                scheduled_id: 1,
                scheduled_at: spacetimedb::TimeDuration::from_micros(60_000_000).into(),
            });
        }
        (false, 1) => {
            jobs.scheduled_id().delete(1);
        }
        _ => {}
    }
}

#[spacetimedb::reducer]
pub fn hp_cleanup(ctx: &ReducerContext) -> Result<(), String> {
    require_gateway(ctx)?;
    backfill(ctx);
    cleanup(ctx);
    Ok(())
}

fn account(ctx: &ReducerContext, value: &serde_json::Value) -> Result<(String, String), String> {
    let invalid = || "inactive session".to_owned();
    let actor = value["actor"].as_str().ok_or_else(invalid)?;
    let principal = value["principal"].as_str().unwrap_or(actor);
    if principal.len() != 64
        || !principal.bytes().all(|b| b.is_ascii_hexdigit())
        || !matches!(
            value["provider"].as_str(),
            Some("email" | "github" | "google" | "oidc")
        )
    {
        return Err(invalid());
    }
    let marker = ctx
        .db
        .cas_record()
        .record_key()
        .find(format!("deleted:{principal}"));
    let current = match marker {
        Some(m) => format!(
            "{:x}",
            Sha3_256::digest(format!("hall-pass/account:{principal}:{}", m.version))
        ),
        None => principal.to_owned(),
    };
    if current != actor {
        return Err(invalid());
    }
    Ok((current, principal.to_owned()))
}

#[spacetimedb::reducer]
pub fn hp_cas(
    ctx: &ReducerContext,
    key: String,
    expected_version: u64,
    value: String,
    delete: bool,
) -> Result<(), String> {
    if !valid_key(&key) {
        return Err("invalid key".to_string());
    }
    let owner = require_gateway(ctx)?;
    if owner != ctx.sender() && (learner_key(&key).is_some() || key.starts_with("deleted:")) {
        return Err("session required".into());
    }
    write_record(ctx, owner, key, expected_version, value, delete)
}

fn write_record(
    ctx: &ReducerContext,
    owner: Identity,
    key: String,
    expected_version: u64,
    value: String,
    delete: bool,
) -> Result<(), String> {
    let current = ctx.db.cas_record().record_key().find(key.clone());
    let version_matches = match &current {
        None => expected_version == 0,
        Some(row) => row.version == expected_version,
    };
    if !version_matches {
        return Err("cas version mismatch".to_string());
    }
    // Page the committed index before this transaction adds its own record.
    backfill(ctx);
    if delete {
        let Some(row) = current else {
            return Err("cas version mismatch".to_string());
        };
        if row.owner != owner {
            return Err("record owner mismatch".to_string());
        }
        remove(ctx, key);
        cleanup(ctx);
        return Ok(());
    }
    let json: serde_json::Value =
        serde_json::from_str(&value).map_err(|_| "value must be valid JSON")?;
    if key.starts_with("sync:") && (json["v"] != 2 || !json["resolved"].is_array()) {
        return Err("invalid study schema".into());
    }
    if key.starts_with("session:") {
        account(ctx, &json)?;
    } else if key.starts_with("auth:code:") && !json["identity"].is_null() {
        account(ctx, &json["identity"])?;
    }
    index_record(ctx, &key, &json);
    if let Some(row) = current {
        if row.owner != owner {
            return Err("record owner mismatch".to_string());
        }
        let version = row
            .version
            .checked_add(1)
            .ok_or_else(|| "version overflow".to_string())?;
        ctx.db.cas_record().record_key().update(CasRecord {
            record_key: key,
            version,
            value,
            owner,
        });
    } else {
        ctx.db.cas_record().insert(CasRecord {
            record_key: key,
            version: 1,
            value,
            owner,
        });
    }
    cleanup(ctx);
    Ok(())
}

struct ActiveAccount {
    owner: Identity,
    actor: String,
    principal: String,
}

// Recheck authorization in the transaction. Logout, reset and deletion
// can race a request that already passed gateway authentication.
fn active_actor(ctx: &ReducerContext, session_key: String) -> Result<ActiveAccount, String> {
    let owner = require_gateway(ctx)?;
    let invalid = || "inactive session".to_owned();
    if !session_key.starts_with("session:") {
        return Err(invalid());
    }
    let records = ctx.db.cas_record();
    let session = records.record_key().find(session_key).ok_or_else(invalid)?;
    let value: serde_json::Value = serde_json::from_str(&session.value).map_err(|_| invalid())?;
    let (actor, principal) = account(ctx, &value)?;
    if value["expiresAt"].as_u64().ok_or_else(invalid)? <= now_ms(ctx) {
        return Err(invalid());
    }
    // Re-check the credential generation inside the same transaction as
    // each protected operation. A reset can race an already authorized request.
    if let Some(row) = records.record_key().find(format!("password:{actor}")) {
        let password: serde_json::Value =
            serde_json::from_str(&row.value).map_err(|_| invalid())?;
        let credential = password["credentialId"].as_str().ok_or_else(invalid)?;
        if password.get("recoveryRequired").is_some()
            || credential.is_empty()
            || password["verifiedAt"].as_u64().unwrap_or(0) == 0
            || value["credentialId"].as_str() != Some(credential)
        {
            return Err(invalid());
        }
    } else if !value["credentialId"].is_null() || value["provider"] == "email" {
        return Err(invalid());
    }
    Ok(ActiveAccount {
        owner,
        actor,
        principal,
    })
}

#[spacetimedb::reducer]
pub fn hp_actor_cas(
    ctx: &ReducerContext,
    session_key: String,
    key: String,
    expected_version: u64,
    value: String,
) -> Result<(), String> {
    let account = active_actor(ctx, session_key)?;
    if learner_key(&key) != Some(account.actor.as_str()) {
        return Err("actor mismatch".into());
    }
    write_record(ctx, account.owner, key, expected_version, value, false)
}

#[spacetimedb::reducer]
pub fn hp_delete_account(ctx: &ReducerContext, session_key: String) -> Result<(), String> {
    let ActiveAccount {
        owner,
        actor,
        principal,
    } = active_actor(ctx, session_key.clone())?;
    let records = ctx.db.cas_record();
    let marker = format!("deleted:{principal}");
    let version = records
        .record_key()
        .find(marker.clone())
        .map_or(0, |row| row.version);
    // Only this authenticated deletion may advance the protected generation.
    write_record(ctx, owner, marker, version, "{}".to_string(), false)?;
    for prefix in ["sync", "profile", "assessment", "password"] {
        remove(ctx, format!("{prefix}:{actor}"));
    }
    remove(ctx, session_key);
    // The marker revokes every outstanding grant even if a large account
    // exceeds this transaction's physical deletion budget.
    let grants: Vec<_> = ctx
        .db
        .retention()
        .actor()
        .filter(&actor)
        .take(128)
        .collect();
    for grant in grants {
        remove(ctx, grant.key);
    }
    Ok(())
}
