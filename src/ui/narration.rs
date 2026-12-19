use std::io;
#[cfg(not(target_os = "ios"))]
use std::{
    io::Write,
    path::Path,
    process::{Child, Command, Stdio},
};

#[cfg(not(target_os = "ios"))]
const SAY_PATH: &str = "/usr/bin/say";

trait SpeechProcess {
    fn playing(&mut self) -> io::Result<bool>;
    fn stop(&mut self);
}

#[cfg(not(target_os = "ios"))]
impl SpeechProcess for Child {
    fn playing(&mut self) -> io::Result<bool> {
        Ok(self.try_wait()?.is_none())
    }

    fn stop(&mut self) {
        terminate_child(self);
    }
}

// UIKit's speech synthesizer stays on the foreground executor.
#[cfg(target_os = "ios")]
type SharedProcess = Box<dyn SpeechProcess>;
#[cfg(not(target_os = "ios"))]
type SharedProcess = Box<dyn SpeechProcess + Send>;

#[derive(Default)]
pub(super) struct Narration {
    process: Option<SharedProcess>,
}

impl Narration {
    pub(super) fn available() -> bool {
        #[cfg(target_os = "ios")]
        {
            true
        }
        #[cfg(not(target_os = "ios"))]
        {
            cfg!(target_os = "macos") && Path::new(SAY_PATH).is_file()
        }
    }

    pub(super) fn start(&mut self, task: &str) -> io::Result<()> {
        self.start_with(task, spawn_say)
    }

    pub(super) fn stop(&mut self) {
        if let Some(mut process) = self.process.take() {
            process.stop();
        }
    }

    pub(super) fn playing(&mut self) -> bool {
        let status = match self.process.as_mut() {
            Some(process) => process.playing(),
            None => return false,
        };

        match status {
            Ok(true) => true,
            Ok(false) => {
                self.process = None;
                false
            }
            Err(_) => {
                self.stop();
                false
            }
        }
    }

    fn start_with(
        &mut self,
        task: &str,
        spawn: impl Fn(&str) -> io::Result<SharedProcess>,
    ) -> io::Result<()> {
        self.stop();

        if task.trim().is_empty() {
            return Ok(());
        }

        self.process = Some(spawn(task)?);
        Ok(())
    }
}

impl Drop for Narration {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(target_os = "ios")]
fn spawn_say(task: &str) -> io::Result<SharedProcess> {
    use std::{ffi::c_void, ptr::NonNull};

    unsafe extern "C" {
        fn hp_narrate(bytes: *const u8, length: usize) -> *mut c_void;
        fn hp_narrating(handle: *mut c_void) -> bool;
        fn hp_narration_release(handle: *mut c_void);
    }

    struct Voice(NonNull<c_void>);
    impl SpeechProcess for Voice {
        fn playing(&mut self) -> io::Result<bool> {
            // The retained synthesizer is live until Drop.
            Ok(unsafe { hp_narrating(self.0.as_ptr()) })
        }
        fn stop(&mut self) {
            // Narration drops the handle immediately after stop.
        }
    }
    impl Drop for Voice {
        fn drop(&mut self) {
            // Stop and release the retained synthesizer exactly once.
            unsafe { hp_narration_release(self.0.as_ptr()) }
        }
    }

    // The native bridge copies the UTF-8 bytes before returning.
    let voice = unsafe { hp_narrate(task.as_ptr(), task.len()) };
    let handle = NonNull::new(voice).ok_or_else(|| io::Error::other("Speech unavailable"))?;
    Ok(Box::new(Voice(handle)))
}

#[cfg(not(target_os = "ios"))]
fn spawn_say(task: &str) -> io::Result<SharedProcess> {
    let mut child = Command::new(SAY_PATH)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;

    let input_result = match child.stdin.take() {
        Some(mut stdin) => stdin.write_all(task.as_bytes()),
        None => Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "say stdin was not available",
        )),
    };

    if let Err(error) = input_result {
        terminate_child(&mut child);
        return Err(error);
    }

    Ok(Box::new(child))
}

#[cfg(not(target_os = "ios"))]
fn terminate_child(child: &mut Child) {
    if child.try_wait().ok().flatten().is_none() {
        let _ = child.kill();
    }
    let _ = child.wait();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct FakeState {
        running: bool,
        stop_calls: usize,
        poll_error: bool,
    }

    struct FakeProcess {
        state: Arc<Mutex<FakeState>>,
    }

    impl FakeProcess {
        fn running(state: Arc<Mutex<FakeState>>) -> Self {
            state.lock().expect("fake state lock poisoned").running = true;
            Self { state }
        }
    }

    impl SpeechProcess for FakeProcess {
        fn playing(&mut self) -> io::Result<bool> {
            let state = self.state.lock().expect("fake state lock poisoned");
            if state.poll_error {
                return Err(io::Error::other("poll failed"));
            }
            Ok(state.running)
        }

        fn stop(&mut self) {
            let mut state = self.state.lock().expect("fake state lock poisoned");
            state.stop_calls += 1;
            state.running = false;
        }
    }

    fn state() -> Arc<Mutex<FakeState>> {
        Arc::new(Mutex::new(FakeState::default()))
    }

    fn fake_factory(state: Arc<Mutex<FakeState>>) -> impl Fn(&str) -> io::Result<SharedProcess> {
        move |_task| -> io::Result<SharedProcess> {
            Ok(Box::new(FakeProcess::running(Arc::clone(&state))))
        }
    }

    fn stop_calls(state: &Arc<Mutex<FakeState>>) -> usize {
        state.lock().expect("fake state lock poisoned").stop_calls
    }

    fn set_running(state: &Arc<Mutex<FakeState>>, running: bool) {
        state.lock().expect("fake state lock poisoned").running = running;
    }

    #[test]
    fn start_passes_task_to_process_factory() {
        let tasks = Arc::new(Mutex::new(Vec::new()));
        let process_state = state();
        let factory_tasks = Arc::clone(&tasks);
        let factory_state = Arc::clone(&process_state);
        let mut narration = Narration::default();

        narration
            .start_with(
                "Inspect the lift",
                move |task| -> io::Result<SharedProcess> {
                    factory_tasks
                        .lock()
                        .expect("task log lock poisoned")
                        .push(task.to_owned());
                    Ok(Box::new(FakeProcess::running(Arc::clone(&factory_state))))
                },
            )
            .expect("start should succeed");

        let tasks = tasks.lock().expect("task log lock poisoned");
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0], "Inspect the lift");
        assert!(narration.process.is_some());
    }

    #[test]
    fn start_replaces_and_stops_current_process() {
        let first_state = state();
        let second_state = state();
        let mut narration = Narration::default();

        narration
            .start_with("first", fake_factory(Arc::clone(&first_state)))
            .expect("first start should succeed");
        narration
            .start_with("second", fake_factory(Arc::clone(&second_state)))
            .expect("second start should succeed");

        assert_eq!(stop_calls(&first_state), 1);
        assert_eq!(stop_calls(&second_state), 0);
        assert!(narration.playing());
    }

    #[test]
    fn blank_task_stops_current_process_without_spawning() {
        let first_state = state();
        let blank_state = state();
        let spawn_calls = Arc::new(Mutex::new(0_usize));
        let factory_calls = Arc::clone(&spawn_calls);
        let mut narration = Narration::default();

        narration
            .start_with("first", fake_factory(Arc::clone(&first_state)))
            .expect("first start should succeed");
        narration
            .start_with(" \n\t", move |_task| -> io::Result<SharedProcess> {
                *factory_calls.lock().expect("spawn count lock poisoned") += 1;
                Ok(Box::new(FakeProcess::running(Arc::clone(&blank_state))))
            })
            .expect("blank start should succeed");

        assert_eq!(*spawn_calls.lock().expect("spawn count lock poisoned"), 0);
        assert_eq!(stop_calls(&first_state), 1);
        assert!(narration.process.is_none());
    }

    #[test]
    fn stop_ends_process_and_is_idempotent() {
        let process_state = state();
        let mut narration = Narration::default();

        narration
            .start_with("stop me", fake_factory(Arc::clone(&process_state)))
            .expect("start should succeed");
        narration.stop();

        assert_eq!(stop_calls(&process_state), 1);
        assert!(!narration.playing());

        narration.stop();
        assert_eq!(stop_calls(&process_state), 1);
    }

    #[test]
    fn playing_clears_process_after_it_finishes() {
        let process_state = state();
        let mut narration = Narration::default();

        narration
            .start_with("finish", fake_factory(Arc::clone(&process_state)))
            .expect("start should succeed");
        assert!(narration.playing());

        set_running(&process_state, false);
        assert!(!narration.playing());
        assert!(narration.process.is_none());
        assert_eq!(stop_calls(&process_state), 0);
    }

    #[test]
    fn playing_error_stops_process() {
        let process_state = state();
        let mut narration = Narration::default();

        narration
            .start_with("poll error", fake_factory(Arc::clone(&process_state)))
            .expect("start should succeed");
        process_state
            .lock()
            .expect("fake state lock poisoned")
            .poll_error = true;

        assert!(!narration.playing());
        assert_eq!(stop_calls(&process_state), 1);
        assert!(narration.process.is_none());
    }

    #[test]
    fn spawn_error_stops_current_process_and_is_returned() {
        let first_state = state();
        let mut narration = Narration::default();

        narration
            .start_with("first", fake_factory(Arc::clone(&first_state)))
            .expect("first start should succeed");
        let error = narration
            .start_with("second", |_task| -> io::Result<SharedProcess> {
                Err(io::Error::other("spawn failed"))
            })
            .expect_err("spawn failure should be returned");

        assert_eq!(error.kind(), io::ErrorKind::Other);
        assert_eq!(stop_calls(&first_state), 1);
        assert!(narration.process.is_none());
        assert!(!narration.playing());
    }

    #[test]
    fn drop_stops_process() {
        let process_state = state();

        {
            let mut narration = Narration::default();
            narration
                .start_with("drop", fake_factory(Arc::clone(&process_state)))
                .expect("start should succeed");
        }

        assert_eq!(stop_calls(&process_state), 1);
    }
}
