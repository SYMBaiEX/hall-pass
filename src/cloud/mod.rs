pub mod bridge;
pub mod store;
pub mod transport;

// Keep this wire format in sync with website/server/sync.js.
fn valid_op_id(id: &str) -> bool {
    let hex = |s: &str| s.bytes().all(|b| b.is_ascii_hexdigit());
    (id.len() >= 16 && id.len() <= 128 && id.len().is_multiple_of(2) && hex(id))
        || (id.len() == 36
            && id.bytes().enumerate().all(|(index, byte)| match index {
                8 | 13 | 18 | 23 => byte == b'-',
                _ => byte.is_ascii_hexdigit(),
            })
            && matches!(id.as_bytes()[14], b'1'..=b'8')
            && matches!(id.as_bytes()[19], b'8' | b'9' | b'a' | b'b' | b'A' | b'B'))
}

#[test]
fn accepts_browser_random_uuid_and_native_hex_ids() {
    assert!(valid_op_id("9d706239-70f0-4eef-9efe-af013bb151e0"));
    assert!(valid_op_id("aedd09ae7b299339c8f022bc9e26dba2"));
    assert!(!valid_op_id("9d706239-70f0-0eef-9efe-af013bb151e0"));
    assert!(!valid_op_id("9d706239-70f0-4eef-0efe-af013bb151e0"));
    assert!(!valid_op_id("aedd09ae7b299339c"));
}
