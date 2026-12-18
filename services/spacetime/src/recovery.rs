// Logical recovery is separate from the portal. Only the module publisher can
// capture one consistent view or populate a fresh, ungranted database.
use super::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Rows = BTreeMap<String, (u64, String)>;
const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_ROWS: usize = 16_384;
const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
const SNAPSHOT_VERSION: u8 = 2;

fn lower_hex(id: &str, len: usize) -> bool {
    id.len() == len
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn positive_integer(value: &Value) -> bool {
    value
        .as_u64()
        .is_some_and(|n| (1..=MAX_SAFE_INTEGER).contains(&n))
}

fn checked_key(key: &str) -> Result<&str, String> {
    let Some((kind @ ("sync" | "profile" | "deleted" | "password" | "assessment"), id)) =
        key.split_once(':')
    else {
        return Err("unsupported recovery row".into());
    };
    if !lower_hex(id, 64) {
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
                            && lock.get("until").is_some_and(positive_integer)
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

// The actor key identifies the mailbox. Only its verified ownership survives a
// disaster. Never carry a password verifier, reset proof or credential ID into
// an archive, even as input to the journal digest.
fn email_owner(value: &Value) -> Result<Option<String>, &'static str> {
    const INVALID: &str = "invalid email recovery record";
    let fields = value.as_object().ok_or(INVALID)?;
    if fields.len() == 1 && value["challenge"]["purpose"] == "register" {
        return Ok(None);
    }
    if !positive_integer(&value["verifiedAt"]) {
        return Err(INVALID);
    }
    let mut count = fields.len();
    if let Some(challenge) = fields.get("challenge") {
        if challenge["purpose"] != "reset" {
            return Err(INVALID);
        }
        count -= 1;
    }
    // A second disaster during an unfinished reset must preserve ownership.
    let recovering = count == 2 && value["recoveryRequired"] == true;
    let verified = count == 4
        && [("salt", 48), ("hash", 128), ("credentialId", 48)]
            .iter()
            .all(|&(key, len)| value[key].as_str().is_some_and(|id| lower_hex(id, len)));
    if !recovering && !verified {
        return Err(INVALID);
    }
    Ok(Some(
        json!({"recoveryRequired":true, "verifiedAt":value["verifiedAt"]}).to_string(),
    ))
}

// Rebuild the post-assessment state without attempts, runner cases or rate
// buckets. A malformed credit must stop capture rather than silently disappear.
fn assessment_credit(value: &Value) -> Result<Option<String>, &'static str> {
    const INVALID: &str = "invalid assessment recovery record";
    let credit = &value["verified"];
    if !value.is_object() {
        return Err(INVALID);
    }
    if credit.is_null() {
        return Ok(None);
    }
    if value["version"] != 1
        || credit.as_object().is_none_or(|fields| fields.len() != 4)
        || credit["assessment"] != "python-core"
        || credit["key"] != "assessment:python-core"
        || !positive_integer(&credit["at"])
        || !credit["challengeId"]
            .as_str()
            .is_some_and(|id| lower_hex(id, 32))
    {
        return Err(INVALID);
    }
    Ok(Some(
        json!({
            "version":1, "verified":credit, "current":null,
            "rates":{"start":[], "submit":[], "run":[]}
        })
        .to_string(),
    ))
}

fn project(kind: &str, value: &Value) -> Result<Option<String>, &'static str> {
    match kind {
        "password" => email_owner(value),
        "assessment" => assessment_credit(value),
        _ => Err("unsupported recovery projection"),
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
        for prefix in ["deleted", "profile", "sync", "password", "assessment"] {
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
                let mut value = row.value;
                if matches!(prefix, "password" | "assessment") {
                    let Ok(json) = serde_json::from_str(&value) else {
                        return "invalid recovery row".into();
                    };
                    value = match project(prefix, &json) {
                        Ok(Some(projected)) => projected,
                        Ok(None) => continue,
                        Err(error) => return error.into(),
                    };
                }
                if journal || prefix == "deleted" {
                    value = journal_value(prefix, &value);
                }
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
            SNAPSHOT_VERSION,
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
            // Accept only the canonical projection. A full credential or
            // pending challenge must fail even with a matching manifest.
            "password" | "assessment" => {
                matches!(project(kind, &json), Ok(Some(projected)) if projected == value)
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_projection_preserves_ownership_across_repeated_recovery() {
        let challenge = json!({"purpose":"reset", "proof":"temporary"});
        let mut credential = json!({
            "verifiedAt":1000, "salt":"a".repeat(48), "hash":"b".repeat(128),
            "credentialId":"c".repeat(48), "challenge":challenge,
        });
        let owner = email_owner(&credential).unwrap().unwrap();
        assert_eq!(owner, r#"{"recoveryRequired":true,"verifiedAt":1000}"#);
        let mut restored: Value = serde_json::from_str(&owner).unwrap();
        assert_eq!(email_owner(&restored).unwrap().unwrap(), owner);
        restored["challenge"] = challenge;
        assert_eq!(email_owner(&restored).unwrap().unwrap(), owner);

        credential["hash"] = json!("incomplete");
        assert!(email_owner(&credential).is_err());
        restored["verifiedAt"] = json!(0);
        assert!(email_owner(&restored).is_err());
        let pending = json!({"challenge":{"purpose":"register"}});
        assert_eq!(email_owner(&pending), Ok(None));
    }

    #[test]
    fn verified_credit_excludes_attempts_and_rate_limits() {
        let mut state = json!({
            "version":1, "current":{"cases":["private"]}, "rates":{"submit":[100]},
            "verified":null
        });
        assert_eq!(assessment_credit(&state), Ok(None));
        state["verified"] = json!({
            "key":"assessment:python-core", "assessment":"python-core",
            "challengeId":"f".repeat(32), "at":1000
        });
        let credit = assessment_credit(&state).unwrap().unwrap();
        let restored: Value = serde_json::from_str(&credit).unwrap();
        assert_eq!(restored["verified"], state["verified"]);
        assert_eq!(restored["current"], Value::Null);
        assert_eq!(
            restored["rates"],
            json!({"run":[], "submit":[], "start":[]})
        );
        assert_eq!(assessment_credit(&restored).unwrap().unwrap(), credit);
        state["verified"]["key"] = json!("unexpected");
        assert!(assessment_credit(&state).is_err());
    }
}
