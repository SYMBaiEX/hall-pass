use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD_NO_PAD, URL_SAFE_NO_PAD},
};
use ed25519_dalek::{Signer, Verifier};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

const TYPE: &str = "assessed_credential";
const TAG: &str = "demo";

#[derive(serde::Serialize)]
struct Claims<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    tag: &'static str,
    id: &'a str,
    subject: &'a str,
    assessment: &'a str,
    review: &'a str,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WireRecord {
    #[serde(rename = "type")]
    kind: String,
    tag: String,
    id: String,
    subject: String,
    assessment: String,
    review: String,
    signature: String,
}

fn validate(label: &str, value: &str) -> anyhow::Result<()> {
    if value.is_empty() || value.len() > 256 || value.chars().any(|c| c.is_control()) {
        anyhow::bail!("invalid {label}");
    }
    Ok(())
}

fn credential_id(review: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"demo-assessed-credential-id/v1\0");
    let len = (review.len() as u64).to_be_bytes();
    hasher.update(&len[..]);
    hasher.update(review.as_bytes());
    format!("demo_acred_{}", URL_SAFE_NO_PAD.encode(hasher.finalize()))
}

fn canonical_bytes(
    id: &str,
    subject: &str,
    assessment: &str,
    review: &str,
) -> anyhow::Result<Vec<u8>> {
    Ok(serde_json::to_vec(&Claims {
        kind: TYPE,
        tag: TAG,
        id,
        subject,
        assessment,
        review,
    })?)
}

pub fn setup(db: &rusqlite::Connection) -> anyhow::Result<()> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS demo_assessed_credentials (id TEXT PRIMARY KEY, subject TEXT NOT NULL, assessment TEXT NOT NULL, review TEXT NOT NULL UNIQUE, revoked INTEGER NOT NULL DEFAULT 0)")?;
    Ok(())
}

pub fn issue(
    db: &rusqlite::Connection,
    key: &ed25519_dalek::SigningKey,
    subject: &str,
    assessment: &str,
    review: &str,
) -> anyhow::Result<serde_json::Value> {
    validate("subject", subject)?;
    validate("assessment", assessment)?;
    validate("review", review)?;
    let id = credential_id(review);
    let existing = db
        .query_row(
            "SELECT subject, assessment, review FROM demo_assessed_credentials WHERE id = ?1",
            params![id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?;
    if let Some((old_subject, old_assessment, old_review)) = existing {
        if old_subject != subject || old_assessment != assessment || old_review != review {
            anyhow::bail!("review identifier already credentialed");
        }
    } else {
        db.execute(
            "INSERT INTO demo_assessed_credentials (id, subject, assessment, review) VALUES (?1, ?2, ?3, ?4)",
            params![id, subject, assessment, review],
        )?;
    }
    let bytes = canonical_bytes(&id, subject, assessment, review)?;
    let signature = key.sign(&bytes);
    Ok(serde_json::json!({
        "type": TYPE, "tag": TAG, "id": id,
        "subject": subject, "assessment": assessment, "review": review,
        "signature": STANDARD_NO_PAD.encode(signature.to_bytes())
    }))
}

pub fn revoke(db: &rusqlite::Connection, id: &str) -> anyhow::Result<()> {
    validate("id", id)?;
    let changed = db.execute(
        "UPDATE demo_assessed_credentials SET revoked = 1 WHERE id = ?1",
        params![id],
    )?;
    if changed == 0 {
        let exists: i64 = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM demo_assessed_credentials WHERE id = ?1)",
            params![id],
            |row| row.get(0),
        )?;
        if exists == 0 {
            anyhow::bail!("unknown credential");
        }
    }
    Ok(())
}

pub fn verify(
    db: &rusqlite::Connection,
    key: &ed25519_dalek::VerifyingKey,
    record: &serde_json::Value,
) -> anyhow::Result<bool> {
    let Ok(wire) = serde_json::from_value::<WireRecord>(record.clone()) else {
        return Ok(false);
    };
    if wire.kind != TYPE || wire.tag != TAG || wire.id != credential_id(&wire.review) {
        return Ok(false);
    }
    let Ok(signature) = STANDARD_NO_PAD.decode(&wire.signature) else {
        return Ok(false);
    };
    let Ok(signature) = ed25519_dalek::Signature::from_slice(&signature) else {
        return Ok(false);
    };
    let bytes = canonical_bytes(&wire.id, &wire.subject, &wire.assessment, &wire.review)?;
    if key.verify(&bytes, &signature).is_err() {
        return Ok(false);
    }
    let row = db.query_row(
        "SELECT subject, assessment, review, revoked FROM demo_assessed_credentials WHERE id = ?1",
        params![wire.id],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?, row.get::<_, i64>(3)?)),
    ).optional()?;
    let Some((subject, assessment, review, revoked)) = row else {
        return Ok(false);
    };
    Ok(revoked == 0
        && subject == wire.subject
        && assessment == wire.assessment
        && review == wire.review)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (rusqlite::Connection, ed25519_dalek::SigningKey) {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        setup(&db).unwrap();
        (db, ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]))
    }

    #[test]
    fn issue_verify_tamper_extra_and_revoke() {
        let (db, key) = fixture();
        let rec = issue(&db, &key, "subject-alias-1", "Rust basics", "review-1").unwrap();
        assert_eq!(rec["tag"].as_str(), Some(TAG));
        assert_eq!(
            rec,
            issue(&db, &key, "subject-alias-1", "Rust basics", "review-1").unwrap()
        );
        assert!(verify(&db, &key.verifying_key(), &rec).unwrap());

        let mut altered = rec.clone();
        altered["subject"] = serde_json::json!("subject-alias-2");
        assert!(!verify(&db, &key.verifying_key(), &altered).unwrap());
        let mut extra = rec.clone();
        extra
            .as_object_mut()
            .unwrap()
            .insert("extra".into(), serde_json::json!(1));
        assert!(!verify(&db, &key.verifying_key(), &extra).unwrap());
        assert!(issue(&db, &key, "subject-alias-1", "Other", "review-1").is_err());
        revoke(&db, rec["id"].as_str().unwrap()).unwrap();
        assert!(!verify(&db, &key.verifying_key(), &rec).unwrap());
    }
}
