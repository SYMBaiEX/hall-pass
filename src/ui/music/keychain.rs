//! Device-local macOS login Keychain. Never pass tokens to a command or file.
use security_framework::passwords::{
    PasswordOptions, delete_generic_password_options, generic_password,
    set_generic_password_options,
};
use sha2::{Digest, Sha256};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

const SERVICE: &str = "Hall Pass · Spotify";
const NOT_FOUND: i32 = -25300; // errSecItemNotFound
// Serialize the cancellation check and the write with logout, not with the network.
static ITEMS: Mutex<()> = Mutex::new(());
pub(super) const READ_ERROR: &str =
    "Couldn’t read Spotify from Keychain. Unlock your keychain or sign in again.";
pub(super) const SAVE_ERROR: &str =
    "Spotify is connected for this session only. Keychain couldn’t save the sign-in.";
pub(super) const REMOVE_ERROR: &str =
    "Couldn’t clear Spotify from Keychain. Remove “Hall Pass · Spotify” in Keychain Access.";

pub(super) struct Slot(String);
impl Slot {
    pub fn for_client(client: &str) -> Self {
        let home = super::home();
        let digest = Sha256::digest(home.as_os_str().as_encoded_bytes());
        Self(format!("{client}.{}", &format!("{digest:x}")[..24]))
    }
    fn options(&self) -> PasswordOptions {
        let mut options = PasswordOptions::new_generic_password(SERVICE, &self.0);
        options.set_access_synchronized(Some(false));
        options
    }
    pub fn load(&self) -> Result<Option<String>, &'static str> {
        let _lock = ITEMS.lock().map_err(|_| READ_ERROR)?;
        match generic_password(self.options()) {
            Ok(bytes) => String::from_utf8(bytes)
                .ok()
                .filter(|v| !v.is_empty())
                .map(Some)
                .ok_or(READ_ERROR),
            Err(e) if e.code() == NOT_FOUND => Ok(None),
            Err(_) => Err(READ_ERROR),
        }
    }
    pub fn save(&self, value: &str, active: impl FnOnce() -> bool) -> bool {
        let Ok(_lock) = ITEMS.lock() else {
            return false;
        };
        active()
            && !value.is_empty()
            && set_generic_password_options(value.as_bytes(), self.options()).is_ok()
    }
    pub fn clear(&self) -> Result<(), &'static str> {
        let _lock = ITEMS.lock().map_err(|_| REMOVE_ERROR)?;
        self.remove()
    }
    pub fn invalidate(&self, valid: &AtomicBool) {
        let Ok(_lock) = ITEMS.lock() else { return };
        if valid.swap(false, Ordering::AcqRel) {
            let _ = self.remove();
        }
    }
    fn remove(&self) -> Result<(), &'static str> {
        match delete_generic_password_options(self.options()) {
            Ok(()) => Ok(()),
            Err(e) if e.code() == NOT_FOUND => Ok(()),
            Err(_) => Err(REMOVE_ERROR),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "uses an isolated disposable macOS Keychain item"]
    fn keychain_roundtrip() {
        let key = Slot::for_client(&format!("test-{}", std::process::id()));
        assert!(key.load().unwrap().is_none());
        assert!(key.save("fixture-one", || true));
        assert!(key.load().unwrap().as_deref() == Some("fixture-one"));
        assert!(key.save("fixture-two", || true));
        assert!(key.load().unwrap().as_deref() == Some("fixture-two"));
        key.clear().unwrap();
        assert!(!key.save("stale", || false));
        assert!(key.load().unwrap().is_none());
        key.clear().unwrap();
    }
}
