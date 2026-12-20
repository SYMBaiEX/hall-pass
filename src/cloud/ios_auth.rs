use anyhow::{Context, Result, bail};
use std::{
    ffi::{CString, c_char, c_int, c_void},
    ptr::NonNull,
};

unsafe extern "C" {
    fn hall_sign_in_start(url: *const c_char) -> *mut c_void;
    fn hall_sign_in_status(handle: *mut c_void) -> c_int;
    fn hall_sign_in_close(handle: *mut c_void);
}

pub(super) struct Browser(NonNull<c_void>);

impl Browser {
    pub(super) fn present(url: &url::Url) -> Result<Self> {
        let address = CString::new(url.as_str())?;
        // SAFETY: start copies this CString before returning a retained handle.
        NonNull::new(unsafe { hall_sign_in_start(address.as_ptr()) })
            .map(Self)
            .context("Could not open the sign-in sheet.")
    }

    pub(super) fn check(&self) -> Result<()> {
        // SAFETY: The handle is live until Drop and status is an atomic property.
        match unsafe { hall_sign_in_status(self.0.as_ptr()) } {
            0 => Ok(()),
            1 => bail!("Sign-in cancelled."),
            _ => bail!("Could not start sign-in. Return to Hall Pass and try again."),
        }
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        // SAFETY: This is the sole owner. The bridge releases on the main queue.
        unsafe { hall_sign_in_close(self.0.as_ptr()) }
    }
}
