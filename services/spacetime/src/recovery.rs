// Logical recovery is separate from the portal. Only the module publisher can
// capture one consistent view or populate a fresh, ungranted database.
use super::*;
use serde_json::Value;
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

fn valid_uuid(value: &Value) -> bool {
    value.as_str().is_some_and(|id| {
        id.len() == 36
            && id.bytes().enumerate().all(|(i, byte)| match i {
                8 | 13 | 18 | 23 => byte == b'-',
                _ => byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase(),
            })
    })
}

fn valid_billing(value: &Value) -> bool {
    const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
    let Some(fields) = value.as_object() else {
        return false;
    };
    !fields.is_empty()
        && fields.iter().all(|(key, field)| match key.as_str() {
            "customer" => field
                .as_str()
                .and_then(|s| s.strip_prefix("cus_"))
                .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric())),
            "session" => field
                .as_str()
                .and_then(|s| s.strip_prefix("cs_"))
                .is_some_and(|id| {
                    !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                }),
            "binding" => valid_uuid(field),
            "attempt" => field.is_null() || valid_uuid(field),
            "lock" => {
                field.is_null()
                    || field.as_object().is_some_and(|lock| {
                        lock.len() == 2
                            && lock.get("token").is_some_and(valid_uuid)
                            && lock
                                .get("until")
                                .and_then(Value::as_u64)
                                .is_some_and(|until| (1..=MAX_SAFE_INTEGER).contains(&until))
                    })
            }
            _ => false,
        })
}

// Billing can create the profile before a learner has chosen a display name.
fn valid_profile(value: &Value) -> bool {
    let Some(fields) = value.as_object() else {
        return false;
    };
    !fields.is_empty()
        && fields.iter().all(|(key, field)| match key.as_str() {
            "name" => field.is_string(),
            "billing" => valid_billing(field),
            _ => false,
        })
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
        let json: Value = serde_json::from_str(&value).map_err(|_| "invalid value")?;
        let valid = match kind {
            "deleted" => value == "{}",
            "profile" => valid_profile(&json),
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
