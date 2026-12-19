use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(not(target_arch = "wasm32"), derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Exercise {
    pub id: String,
    pub kind: String,
    pub task: String,
    pub solution: String,
    pub hint: String,
    pub feedback: String,
    pub xp: u16,
    #[serde(default)]
    pub options: Vec<String>,
    /// Portfolio only. Zero selects the standard draft minimum.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub min_words: u16,
    /// Portfolio only. Zero means the byte limit alone sets the ceiling.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub max_words: u16,
    #[serde(default)]
    pub starter: String,
    #[serde(default)]
    pub files: BTreeMap<String, String>,
    #[serde(default)]
    pub tests: String,
    #[serde(default)]
    pub expected: String,
    /// Test the same circuit with a balanced and a constant oracle.
    #[serde(default)]
    pub compare_oracle: bool,
}
fn is_zero(n: &u16) -> bool {
    *n == 0
}
impl Exercise {
    pub fn initial(&self) -> &str {
        if !self.starter.is_empty() {
            return &self.starter;
        }
        match self.kind.as_str() {
            "hash" => "Hall Pass",
            "sig" => "Pay 6",
            "mine" | "rate" => "0",
            "votes" => "50,40",
            "line" => "0,0",
            "pods" => "1",
            _ => "",
        }
    }
    pub fn editor_language(&self) -> &'static str {
        match self.kind.as_str() {
            "py" => "python",
            "ts" => "typescript",
            "js" => "javascript",
            "sql" => "sql",
            _ => "text",
        }
    }

    pub fn code(&self) -> bool {
        matches!(self.kind.as_str(), "py" | "js" | "ts" | "sql")
    }
    pub fn word_bounds(&self) -> (usize, Option<usize>) {
        (
            usize::from(self.min_words).max(crate::grade::PORTFOLIO_MIN_WORDS),
            (self.max_words != 0).then_some(usize::from(self.max_words)),
        )
    }
    pub fn portfolio(&self) -> bool {
        self.kind == "portfolio"
    }
    pub fn lab(&self) -> bool {
        !self.code()
            && !self.portfolio()
            && !matches!(self.kind.as_str(), "pick" | "order" | "answer")
    }
    pub fn label(&self) -> &'static str {
        Self::kind_label(&self.kind)
    }
    pub fn kind_label(kind: &str) -> &'static str {
        match kind {
            "py" => "Python 3",
            "js" => "JavaScript",
            "ts" => "TypeScript",
            "sql" => "SQLite",
            "order" => "Sequence",
            "pick" => "Knowledge check",
            "answer" => "Short answer",
            "portfolio" => "Portfolio",
            "hash" => "SHA-256",
            "mine" => "Proof of work",
            "circuit" => "Circuit builder",
            "pair" => "Two-qubit circuit",
            "line" => "Model fitting",
            "votes" => "Stake simulator",
            "utxo" => "Transaction builder",
            "locks" => "Scheduler",
            "pods" => "Replica controller",
            "tlv" => "Byte inspector",
            "rate" => "Q-learning",
            "sig" => "Signature lab",
            _ => "Unknown",
        }
    }
}
