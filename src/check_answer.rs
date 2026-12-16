//! Pure checks shared by the native grader and the WebAssembly practice view.
pub fn matches_answer(kind: &str, input: &str, target: &str) -> bool {
    let s = input.trim();
    match kind {
        "answer" => {
            s.to_lowercase() == target.trim().to_lowercase()
                || matches!((s.parse::<f64>(),target.parse::<f64>()),(Ok(a),Ok(b)) if (a-b).abs()<1e-8)
        }
        "pick" | "order" => s == target,
        _ => false,
    }
}
