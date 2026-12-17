// Logical recovery is separate from the portal. Only the module publisher can
// capture one consistent view or populate a fresh, ungranted database.
use super::*;
use std::collections::BTreeMap;

type Rows = BTreeMap<String, (u64, String)>;
const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_ROWS: usize = 16_384;

fn checked_key(key: &str) -> Result<&str, String> {
    let Some((kind @ ("sync" | "profile" | "deleted"), id)) = key.split_once(':') else {
        return Err("unsupported recovery row".into());
    };
    if id.len() != 64
        || !id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err("invalid recovery identifier".into());
    }
    Ok(kind)
}

fn journal_value(kind: &str, value: &str) -> String {
    if kind == "deleted" {
        "{}".to_owned()
    } else {
        format!("{:x}", Sha3_256::digest(value.as_bytes()))
    }
}

#[spacetimedb::procedure]
pub fn hp_study_snapshot(ctx: &mut spacetimedb::ProcedureContext, journal: bool) -> String {
    ctx.with_tx(|tx| {
        if require_gateway(tx) != Ok(tx.sender()) {
            return "denied".into();
        }
        // The separate journal sees only deletion generations and a manifest
        // of live payloads. An omission or a concurrent edit must block restore.
        let mut rows = Rows::new();
        let mut bytes = 0;
        for prefix in ["deleted", "profile", "sync"] {
            let start = format!("{prefix}:");
            let end = format!("{prefix};");
            for row in tx
                .db
                .cas_record()
                .by_key()
                .filter(start.as_str()..end.as_str())
            {
                if checked_key(&row.record_key).is_err() || row.owner != tx.sender() {
                    return "invalid recovery row".into();
                }
                let value = if journal || prefix == "deleted" {
                    journal_value(prefix, &row.value)
                } else {
                    row.value
                };
                bytes += row.record_key.len() + value.len();
                if bytes > MAX_BYTES || rows.len() >= MAX_ROWS {
                    return "snapshot limit exceeded".into();
                }
                rows.insert(row.record_key, (row.version, value));
            }
        }
        let result = serde_json::to_string(&(
            tx.database_identity().to_string(),
            tx.timestamp.to_micros_since_unix_epoch(),
            rows,
        ))
        .unwrap_or_default();
        if result.len() > MAX_BYTES {
            return "snapshot limit exceeded".into();
        }
        result
    })
}

#[spacetimedb::reducer]
pub fn hp_restore_study(
    ctx: &ReducerContext,
    source: String,
    destination: String,
    data: String,
    manifest: String,
) -> Result<(), String> {
    let owner = require_gateway(ctx)?;
    if owner != ctx.sender() {
        return Err("publisher only".into());
    }
    if destination != ctx.database_identity().to_string()
        || source == destination
        || ctx.db.portal_grant().count() != 0
        || ctx.db.cas_record().count() != 0
    {
        return Err("require a separate empty recovery database without a portal".into());
    }
    if data.len() > MAX_BYTES || manifest.len() > MAX_BYTES {
        return Err("recovery limit exceeded".into());
    }
    let rows: Rows = serde_json::from_str(&data).map_err(|_| "invalid recovery data")?;
    let mut expected: Rows = serde_json::from_str(&manifest).map_err(|_| "invalid journal")?;
    if rows.len() > MAX_ROWS || rows.len() != expected.len() {
        return Err("recovery record count mismatch".into());
    }
    for (record_key, (version, value)) in rows {
        let kind = checked_key(&record_key)?;
        let json: serde_json::Value = serde_json::from_str(&value).map_err(|_| "invalid value")?;
        let valid = match kind {
            "deleted" => value == "{}",
            "profile" => json["name"].is_string(),
            "sync" => {
                json["v"] == 2
                    && json["resolved"].is_array()
                    && json["events"].is_array()
                    && json["seen"].is_array()
                    && json["cursor"].is_u64()
            }
            _ => false,
        };
        if version == 0 || !valid {
            return Err("invalid recovery record".into());
        }
        if expected.remove(&record_key) != Some((version, journal_value(kind, &value))) {
            return Err("recovery journal mismatch".into());
        }
        ctx.db.cas_record().insert(CasRecord {
            record_key,
            version,
            value,
            owner,
        });
    }
    Ok(())
}
