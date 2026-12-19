//! UIKit presents on GPUI's foreground executor. No provider gets a URL to
//! the live profile, library or drafts. Each export is a single temporary copy.
use super::{Cx, profile};
use anyhow::{Context as _, Result, ensure};
use futures_channel::oneshot;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

#[repr(i32)]
pub(super) enum Action {
    Import = 0,
    Share = 1,
    Play = 2,
}

unsafe extern "C" {
    fn hp_present_file(
        action: i32,
        path: *const c_char,
        context: *mut c_void,
        result: extern "C" fn(*mut c_void, i32, *const c_char),
    );
}

enum Outcome {
    Cancelled,
    Picked(PathBuf),
    Shared,
}
type Sender = oneshot::Sender<Result<Outcome>>;

extern "C" fn finish(context: *mut c_void, status: i32, path: *const c_char) {
    // HPFileRequest consumes this box exactly once, including on dismissal.
    let sender = unsafe { Box::from_raw(context.cast::<Sender>()) };
    let outcome = match status {
        0 => Ok(Outcome::Cancelled),
        1 if path.is_null() => Ok(Outcome::Shared),
        1 => {
            // The NSURL owns this pointer only during the callback.
            let bytes = unsafe { CStr::from_ptr(path) }.to_bytes();
            Ok(Outcome::Picked(PathBuf::from(std::ffi::OsStr::from_bytes(
                bytes,
            ))))
        }
        _ => Err(anyhow::anyhow!(
            "Couldn’t open or share the file. Try again."
        )),
    };
    let _ = sender.send(outcome);
}

async fn present(action: Action, path: &Path) -> Result<Outcome> {
    let path = CString::new(path.as_os_str().as_bytes())?;
    let (sender, receiver) = oneshot::channel::<Result<Outcome>>();
    // UIKit copies the path before returning and retains the sender until done.
    unsafe {
        hp_present_file(
            action as i32,
            path.as_ptr(),
            Box::into_raw(Box::new(sender)).cast(),
            finish,
        );
    }
    receiver.await?
}

pub(super) async fn pick_json() -> Result<Option<PathBuf>> {
    match present(Action::Import, Path::new("")).await? {
        Outcome::Picked(path) => Ok(Some(path)),
        Outcome::Cancelled => Ok(None),
        Outcome::Shared => anyhow::bail!("No document was selected."),
    }
}

fn stage(name: &str, data: &[u8]) -> Result<(tempfile::TempDir, PathBuf)> {
    ensure!(
        Path::new(name).file_name() == Some(name.as_ref()),
        "Invalid file name"
    );
    let dir = tempfile::tempdir()?;
    let path = dir.path().join(name);
    std::fs::write(&path, data).context("Couldn’t prepare a file copy")?;
    Ok((dir, path))
}

pub(super) fn export(
    cx: &mut Cx,
    action: Action,
    name: String,
    prepare: impl FnOnce() -> Result<Vec<u8>> + Send + 'static,
) {
    cx.spawn(async move |this, cx| {
        let staged = cx
            .background_executor()
            .spawn(async move { stage(&name, &prepare()?) })
            .await;
        let sharing = matches!(action, Action::Share);
        let result = match staged {
            Ok((_dir, path)) => present(action, &path).await,
            Err(error) => Err(error),
        };
        let message = match result {
            Ok(Outcome::Shared) => profile::FILE_SHARED.to_string(),
            Ok(Outcome::Cancelled) if sharing => profile::EXPORT_CANCELLED.into(),
            Err(error) if sharing => format!("{} {error:#}", profile::EXPORT_FAILED),
            Err(error) => format!("{error:#}"),
            _ => return,
        };
        let _ = this.update(cx, |hall, cx| {
            hall.msg = message;
            cx.notify();
        });
    })
    .detach();
}
