//! Run the same isolated worker used by the web client, with a fresh WebKit
//! website data store and no application file access or script message handlers.
use super::OUTPUT_LIMIT;
use anyhow::{Result, ensure};
use std::collections::BTreeMap;

unsafe extern "C" {
    fn hall_python_run(
        program: *const u8,
        program_len: usize,
        request: *const u8,
        request_len: usize,
        output: *mut u8,
        capacity: usize,
        success: *mut bool,
    ) -> usize;
}

pub(super) fn run(source: &str, tests: &str, files: &BTreeMap<String, String>) -> Result<String> {
    // callAsyncJavaScript takes an async function body, not an ES module.
    // Keep untrusted data out of that body and pass it as an argument.
    let program = include_str!("../../website/execution.js").replacen(
        "export async function execute",
        "async function execute",
        1,
    ) + r#"
            try {
                return {output: await execute(request, request.source, new AbortController().signal)}
            } catch (err) {
                return {error: String(err).slice(-3000)}
            }"#;
    let request = serde_json::to_vec(&serde_json::json!({
        "kind": "py", "source": source, "tests": tests, "files": files
    }))?;
    let mut output = vec![0; OUTPUT_LIMIT];
    let mut success = false;
    // SAFETY: The bridge copies the input before dispatching onto the main
    // queue. Only the calling thread writes to these buffers before returning.
    let written = unsafe {
        hall_python_run(
            program.as_ptr(),
            program.len(),
            request.as_ptr(),
            request.len(),
            output.as_mut_ptr(),
            output.len(),
            &mut success,
        )
    };
    ensure!(written < OUTPUT_LIMIT, "Limit output to 32 KB.");
    output.truncate(written);
    let text = String::from_utf8(output)?;
    ensure!(success, "{text}");
    Ok(text)
}
