//! One playback-only output per window. The audio graph stays off the UI thread.
use std::ffi::c_void;
use std::ptr::NonNull;

unsafe extern "C" {
    fn hp_voice_new(rate: u32) -> *mut c_void;
    fn hp_voice_push(output: *mut c_void, pcm: *const i16, length: u32);
    fn hp_voice_stop(output: *mut c_void);
    fn hp_voice_release(output: *mut c_void);
}

#[derive(Default)]
pub(super) struct Output {
    handle: Option<NonNull<c_void>>,
    playing: bool,
}

impl Output {
    pub fn play(&mut self, samples: &[i16]) {
        if samples.is_empty() {
            return;
        }
        // SAFETY: we own one retained handle. push copies the bounded PCM
        // slice before returning. No Rust pointers survive the call.
        unsafe {
            if self.handle.is_none() {
                self.handle = NonNull::new(hp_voice_new(super::voice::RATE));
            }
            if let Some(handle) = self.handle {
                hp_voice_push(handle.as_ptr(), samples.as_ptr(), samples.len() as u32);
                self.playing = true;
            }
        }
    }
    pub fn stop(&mut self) {
        if self.playing
            && let Some(handle) = self.handle
        {
            // SAFETY: handle stays retained until Drop.
            unsafe { hp_voice_stop(handle.as_ptr()) };
            self.playing = false;
        }
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            // SAFETY: the handle is released exactly once.
            unsafe { hp_voice_release(handle.as_ptr()) };
        }
    }
}
