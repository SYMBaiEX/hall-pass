use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use schemars::JsonSchema;
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub const MAX: u64 = 16 * 1024 * 1024;
pub const APP: &str = env!("CARGO_PKG_VERSION");
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Module {
    pub format: u16,
    pub id: String,
    pub version: String,
    pub requires: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub license: String,
    pub category: String,
    pub difficulty: String,
    pub tags: Vec<String>,
    pub objectives: Vec<String>,
    pub prerequisites: Vec<String>,
    pub minutes: u32,
    pub published: String,
    pub revised: String,
    #[serde(default)]
    pub dependencies: BTreeMap<String, String>,
    #[serde(default)]
    pub assets: Vec<Asset>,
    pub certificate: bool,
    pub courses: Vec<Course>,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub id: String,
    pub kind: String,
    pub caption: String,
    pub data: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Course {
    pub id: String,
    pub title: String,
    pub section: String,
    pub description: String,
    pub project: bool,
    pub chapters: Vec<Chapter>,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Chapter {
    pub id: String,
    pub title: String,
    pub lessons: Vec<Lesson>,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub body: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub primer: String,
    #[serde(default)]
    pub example: String,
    #[serde(default)]
    pub assets: Vec<String>,
    #[serde(default)]
    pub sources: Vec<Citation>,
    pub exercise: Exercise,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Citation {
    pub url: String,
    pub checked: String,
    #[serde(default)]
    pub revision: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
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
pub fn date(s: &str) -> Result<chrono::NaiveDate> {
    ensure!(
        s.len() == 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-',
        "use YYYY-MM-DD"
    );
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").context("use YYYY-MM-DD")
}
pub fn slug(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 86
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !id.starts_with('-')
        && !id.ends_with('-')
}
pub fn namespace(id: &str) -> bool {
    id.len() <= 100 && id.contains('.') && id.split('.').all(slug)
}
pub fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    ensure!(bytes.len() as u64 <= MAX, "package exceeds 16 MiB");
    let mut d = serde_json::Deserializer::from_slice(bytes);
    let parsed = serde_path_to_error::deserialize(&mut d)?;
    d.end()?;
    Ok(parsed)
}
pub fn parse(bytes: &[u8], official: bool) -> Result<Module> {
    let m: Module = decode(bytes)?;
    ensure!(
        m.format == 1,
        "format {} incompatible. Use format 1",
        m.format
    );
    ensure!(
        namespace(&m.id) && (official || !m.id.starts_with("org.hallpass.")),
        "id must be a reverse-domain slug. org.hallpass.* is reserved"
    );
    Version::parse(&m.version).context("invalid content version")?;
    ensure!(
        VersionReq::parse(&m.requires)
            .context("requires must be a SemVer requirement")?
            .matches(&Version::parse(APP)?),
        "requires Hall Pass {}. This app is {}",
        m.requires,
        APP
    );
    ensure!(
        date(&m.revised)? >= date(&m.published)?,
        "revised cannot precede published"
    );
    ensure!(
        !m.courses.is_empty()
            && m.minutes > 0
            && !m.objectives.is_empty()
            && (1..=50).contains(&m.courses.len()),
        "include 1–50 courses, objectives and minutes"
    );
    ensure!(
        [
            &m.title,
            &m.description,
            &m.license,
            &m.author,
            &m.category,
            &m.difficulty
        ]
        .iter()
        .all(|s| !s.trim().is_empty()),
        "fill in title, description, license, author, category and difficulty"
    );
    ensure!(
        matches!(
            m.difficulty.as_str(),
            "Beginner" | "Intermediate" | "Advanced" | "Mixed"
        ),
        "difficulty must be Beginner, Intermediate, Advanced or Mixed"
    );
    for (k, v) in &m.dependencies {
        ensure!(namespace(k) && k != &m.id, "invalid or self dependency {k}");
        VersionReq::parse(v).with_context(|| format!("dependencies.{k} needs a version range"))?;
    }
    let mut ids = HashSet::new();
    let mut check = |kind: &str, id: &str| -> Result<()> {
        ensure!(
            slug(id) && ids.insert(format!("{kind}/{id}")),
            "invalid or duplicate {kind} id '{id}' (use unique lowercase slugs)"
        );
        Ok(())
    };
    for a in &m.assets {
        check("asset", &a.id)?;
        ensure!(
            !a.caption.trim().is_empty() && !a.data.is_empty(),
            "asset {} needs caption and data",
            a.id
        );
        match a.kind.as_str() {
            "diagram" | "text" => {}
            "png" => {
                let b = STANDARD
                    .decode(&a.data)
                    .with_context(|| format!("asset {} needs base64 PNG", a.id))?;
                let mut reader = png::Decoder::new(std::io::Cursor::new(b))
                    .read_info()
                    .with_context(|| format!("asset {} invalid PNG", a.id))?;
                ensure!(
                    reader.info().animation_control.is_none()
                        && reader.info().width <= 2048
                        && reader.info().height <= 2048,
                    "asset {} must be static PNG, max 2048px",
                    a.id
                );
                let mut buf = vec![0; reader.output_buffer_size().context("invalid PNG length")?];
                reader
                    .next_frame(&mut buf)
                    .with_context(|| format!("asset {} incomplete PNG", a.id))?;
            }
            "wav" => {
                let b = STANDARD.decode(&a.data)?;
                ensure!(
                    valid_audio(&b),
                    "asset {} needs a canonical mono or stereo 16-bit PCM WAV at 8–48 kHz",
                    a.id
                );
            }
            "mp4" => {
                let b = STANDARD.decode(&a.data)?;
                ensure!(
                    b.get(4..8) == Some(b"ftyp"),
                    "asset {} missing MP4 header",
                    a.id
                )
            }
            _ => bail!(
                "unknown asset type {}. Use diagram, text, png, wav or mp4",
                a.kind
            ),
        }
    }
    let mut total = 0;
    for c in &m.courses {
        check("course", &c.id)?;
        ensure!(
            !c.title.trim().is_empty()
                && !c.description.is_empty()
                && !c.section.is_empty()
                && !c.chapters.is_empty(),
            "course {} needs title, description, section and chapters",
            c.id
        );
        for h in &c.chapters {
            check("chapter", &h.id)?;
            ensure!(
                !h.title.trim().is_empty() && !h.lessons.is_empty(),
                "chapter {} needs title and lessons",
                h.id
            );
            for l in &h.lessons {
                total += 1;
                ensure!(total <= 2000, "split modules over 2000 lessons");
                check("lesson", &l.id)?;
                check("exercise", &l.exercise.id)?;
                ensure!(
                    !l.title.trim().is_empty() && !l.body.trim().is_empty(),
                    "lesson {} needs title and body",
                    l.id
                );
                for id in &l.assets {
                    ensure!(
                        m.assets.iter().any(|a| &a.id == id),
                        "lesson {} references missing asset {id}",
                        l.id
                    )
                }
                for s in &l.sources {
                    ensure!(
                        url::Url::parse(&s.url)
                            .is_ok_and(|u| u.scheme() == "https" && u.host().is_some())
                            && date(&s.checked).is_ok(),
                        "lesson {} needs HTTPS source and checked date",
                        l.id
                    )
                }
                l.exercise.validate().with_context(|| {
                    format!(
                        "{} / {} / lesson {} / exercise {}",
                        c.id, h.id, l.id, l.exercise.id
                    )
                })?;
            }
        }
    }
    Ok(m)
}

impl Module {
    pub fn path(&self) -> Vec<&Lesson> {
        self.courses.iter().flat_map(Course::lessons).collect()
    }
    pub fn uid(&self, l: &Lesson) -> String {
        format!("{}/{}", self.id, l.id)
    }
    pub fn credit(&self, l: &Lesson) -> String {
        format!("{}/exercise/{}", self.id, l.exercise.id)
    }
}
impl Course {
    pub fn lessons(&self) -> Vec<&Lesson> {
        self.chapters.iter().flat_map(|h| &h.lessons).collect()
    }
}
impl Exercise {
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
    pub fn label(&self) -> &str {
        match self.kind.as_str() {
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
    fn validate(&self) -> Result<()> {
        ensure!(
            self.label() != "Unknown",
            "unsupported kind '{}'",
            self.kind
        );
        ensure!((1..=100).contains(&self.xp), "xp must be 1–100");
        ensure!(
            [&self.task, &self.hint, &self.feedback, &self.solution]
                .iter()
                .all(|v| !v.trim().is_empty()),
            "add task, hint, feedback and solution"
        );
        ensure!(
            self.portfolio() || (self.min_words == 0 && self.max_words == 0),
            "min_words and max_words are only for portfolio exercises"
        );
        if self.compare_oracle {
            ensure!(
                self.kind == "pair"
                    && self
                        .solution
                        .split_whitespace()
                        .filter(|g| *g == "CX")
                        .count()
                        == 1,
                "compare_oracle needs a two-wire solution with exactly one CX"
            );
        }
        if matches!(self.kind.as_str(), "pick" | "order") {
            ensure!(
                (2..=12).contains(&self.options.len())
                    && self.options.iter().collect::<HashSet<_>>().len() == self.options.len()
                    && self
                        .options
                        .iter()
                        .all(|s| !s.trim().is_empty() && !s.contains('~')),
                "options need 2–12 distinct nonempty entries without ~"
            );
            let mut solution = self.solution.split('~').collect::<Vec<_>>();
            solution.sort();
            let mut options = self.options.iter().map(String::as_str).collect::<Vec<_>>();
            options.sort();
            ensure!(
                if self.kind == "pick" {
                    self.options.contains(&self.solution)
                } else {
                    solution == options
                },
                "solution must match available options"
            );
        }
        if self.code() {
            ensure!(
                !self.starter.is_empty() && !self.expected.is_empty(),
                "code needs starter and expected output"
            );
            ensure!(
                self.files.len() <= 6 && self.files.keys().all(|n| slug(n)),
                "files need at most six lowercase slug keys"
            );
            if self.kind == "sql" {
                for (name, setup) in &self.files {
                    let marker = format!("--- {name} ---");
                    ensure!(
                        !setup.trim().is_empty()
                            && self.expected.lines().filter(|line| *line == marker).count() == 1,
                        "SQL dataset {name} needs setup and a single {marker} line in expected"
                    );
                }
            }
            ensure!(
                self.tests.len()
                    + self.solution.len()
                    + self.starter.len()
                    + self.files.values().map(String::len).sum::<usize>()
                    < 96000,
                "shorten the exercise files below 96 KB"
            );
        } else {
            ensure!(
                self.files.is_empty() && self.tests.is_empty(),
                "files and tests require code"
            );
            if self.portfolio() {
                ensure!(
                    self.starter.is_empty() && self.expected.is_empty(),
                    "portfolio responses use a blank page and a rubric. Remove starter and expected"
                );
                let mut criteria = HashSet::new();
                ensure!(
                    (3..=5).contains(&self.options.len())
                        && self.options.iter().all(|item| {
                            let criterion = item
                                .split_whitespace()
                                .collect::<Vec<_>>()
                                .join(" ")
                                .to_lowercase();
                            !criterion.is_empty()
                                && !criterion.contains('~')
                                && criteria.insert(criterion)
                        }),
                    "portfolio needs 3–5 distinct nonempty rubric criteria without ~"
                );
                let (minimum, maximum) = self.word_bounds();
                ensure!(
                    self.min_words == 0
                        || usize::from(self.min_words) >= crate::grade::PORTFOLIO_MIN_WORDS,
                    "min_words must be at least {} when specified",
                    crate::grade::PORTFOLIO_MIN_WORDS
                );
                ensure!(
                    maximum.is_none_or(|n| n >= minimum.max(crate::grade::PORTFOLIO_MODEL_WORDS)),
                    "max_words must allow the minimum and a {}-word model",
                    crate::grade::PORTFOLIO_MODEL_WORDS
                );
                let (ready, reason) = crate::grade::portfolio_check(
                    &self.solution,
                    minimum.max(crate::grade::PORTFOLIO_MODEL_WORDS),
                    maximum,
                );
                ensure!(ready, "portfolio model response. {reason}");
                return Ok(());
            }
            ensure!(
                crate::grade::evaluate(self, &self.solution).pass,
                "solution fails simulation. Check exercise configuration"
            );
        }
        Ok(())
    }
}

// Authoring v1 accepts a canonical WAVE header, with no ancillary chunks.
fn valid_audio(b: &[u8]) -> bool {
    if b.len() <= 44 || &b[..4] != b"RIFF" || &b[8..16] != b"WAVEfmt " || &b[36..40] != b"data" {
        return false;
    }
    let word = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]) as u32;
    let long = |i: usize| word(i) | word(i + 2) << 16;
    let channels = word(22);
    let rate = long(24);
    let len = long(40);
    long(4) as usize == b.len() - 8
        && long(16) == 16
        && word(20) == 1
        && matches!(channels, 1 | 2)
        && (8000..=48000).contains(&rate)
        && long(28) == rate * channels * 2
        && word(32) == channels * 2
        && word(34) == 16
        && len as usize == b.len() - 44
        && len.is_multiple_of(channels * 2)
}
