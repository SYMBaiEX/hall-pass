use spacetimedb::{Identity, ReducerContext, Table};

#[spacetimedb::table(accessor = gateway_owner, private)]
pub struct GatewayOwner {
    #[primary_key]
    pub id: u64,
    pub owner: Identity,
}

#[spacetimedb::table(accessor = cas_record, private)]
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

#[spacetimedb::procedure]
pub fn hp_get(ctx: &mut spacetimedb::ProcedureContext, key: String) -> String {
    ctx.with_tx(|tx| {
        if require_gateway(tx).is_err() || !valid_key(&key) {
            return "denied".into();
        }
        match tx.db.cas_record().record_key().find(key.clone()) {
            None => "null".into(),
            Some(r) => format!("[{},{}]", r.version, r.value),
        }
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

fn valid_json(value: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(value).is_ok()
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
    if !delete && !valid_json(&value) {
        return Err("value must be valid JSON".to_string());
    }
    let current = ctx.db.cas_record().record_key().find(key.clone());
    let version_matches = match &current {
        None => expected_version == 0,
        Some(row) => row.version == expected_version,
    };
    if !version_matches {
        return Err("cas version mismatch".to_string());
    }
    if delete {
        let Some(row) = current else {
            return Err("cas version mismatch".to_string());
        };
        if row.owner != owner {
            return Err("record owner mismatch".to_string());
        }
        ctx.db.cas_record().record_key().delete(key);
        return Ok(());
    }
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
    Ok(())
}

// Check the session in the same transaction as the write. A request that
// passed gateway authentication before logout or deletion can still be in flight.
fn active_actor(ctx: &ReducerContext, session_key: String) -> Result<(String, u64), String> {
    require_gateway(ctx)?;
    let invalid = || "inactive session".to_owned();
    if !session_key.starts_with("session:") {
        return Err(invalid());
    }
    let records = ctx.db.cas_record();
    let session = records.record_key().find(session_key).ok_or_else(invalid)?;
    let value: serde_json::Value = serde_json::from_str(&session.value).map_err(|_| invalid())?;
    let actor = value["actor"].as_str().ok_or_else(invalid)?;
    let created = value["createdAt"].as_u64().ok_or_else(invalid)?;
    // Re-check the credential generation inside the same transaction as
    // the protected write. A reset can race an already authorized request.
    if let Some(row) = records.record_key().find(format!("password:{actor}")) {
        let password: serde_json::Value =
            serde_json::from_str(&row.value).map_err(|_| invalid())?;
        let credential = password["credentialId"].as_str().ok_or_else(invalid)?;
        if credential.is_empty()
            || password["verifiedAt"].as_u64().unwrap_or(0) == 0
            || value["credentialId"].as_str() != Some(credential)
        {
            return Err(invalid());
        }
    } else if !value["credentialId"].is_null() {
        return Err(invalid());
    }
    if let Some(row) = records.record_key().find(format!("deleted:{actor}")) {
        let marker: serde_json::Value = serde_json::from_str(&row.value).map_err(|_| invalid())?;
        if marker["at"].as_u64().ok_or_else(invalid)? >= created {
            return Err(invalid());
        }
    }
    Ok((actor.to_owned(), created))
}

#[spacetimedb::reducer]
pub fn hp_actor_cas(
    ctx: &ReducerContext,
    session_key: String,
    key: String,
    expected_version: u64,
    value: String,
) -> Result<(), String> {
    let (actor, _) = active_actor(ctx, session_key)?;
    if !["sync", "profile", "assessment"]
        .iter()
        .any(|prefix| key == format!("{prefix}:{actor}"))
    {
        return Err("actor mismatch".into());
    }
    hp_cas(ctx, key, expected_version, value, false)
}

#[spacetimedb::reducer]
pub fn hp_delete_account(ctx: &ReducerContext, session_key: String, at: u64) -> Result<(), String> {
    let (actor, created) = active_actor(ctx, session_key.clone())?;
    let records = ctx.db.cas_record();
    let marker = format!("deleted:{actor}");
    let version = records
        .record_key()
        .find(marker.clone())
        .map_or(0, |row| row.version);
    hp_cas(
        ctx,
        marker,
        version,
        serde_json::json!({"at": at.max(created)}).to_string(),
        false,
    )?;
    for prefix in ["sync", "profile", "assessment", "password"] {
        records.record_key().delete(format!("{prefix}:{actor}"));
    }
    records.record_key().delete(session_key);
    Ok(())
}
