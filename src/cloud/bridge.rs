use crate::progress::{DraftConflict, Profile};
use anyhow::{Result, anyhow, bail};
use chrono::{NaiveDate, TimeZone};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

const CATALOG_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/sync.json"));
const MAX_VALUE: usize = 96 * 1024;
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

#[derive(Clone, Debug)]
struct OfficialLesson {
    module: String,
    lesson: String,
    exercise: String,
    revision: String,
    kind: String,
    xp: u16,
    credit: String,
    uid: String,
    order: usize,
}

#[derive(Default, Debug)]
struct ChapterInfo {
    id: String,
    lessons: Vec<String>,
}

#[derive(Default, Debug)]
struct CourseInfo {
    id: String,
    title: String,
    project: bool,
    chapters: Vec<ChapterInfo>,
}

#[derive(Default, Debug)]
struct ModuleInfo {
    title: String,
    version: String,
    certificate: bool,
    courses: Vec<CourseInfo>,
}

#[derive(Default, Debug)]
struct Catalog {
    lessons: Vec<OfficialLesson>,
    by_lesson: BTreeMap<String, OfficialLesson>,
    by_credit: BTreeMap<String, OfficialLesson>,
    by_uid: BTreeMap<String, String>,
    modules: BTreeMap<String, ModuleInfo>,
}

fn string<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key)?.as_str()
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| parse_catalog().unwrap_or_default())
}

fn lesson(module: &str, value: &Value, order: usize) -> Option<OfficialLesson> {
    let lesson = string(value, "id")?;
    let exercise = string(value, "exerciseId")?;
    let revision = string(value, "revision")?;
    let xp = u16::try_from(value.get("xp")?.as_u64()?).ok()?;
    if !(1..=100).contains(&xp) {
        return None;
    }
    Some(OfficialLesson {
        module: module.into(),
        lesson: lesson.into(),
        exercise: exercise.into(),
        revision: revision.into(),
        kind: string(value, "kind").unwrap_or_default().into(),
        xp,
        credit: format!("{module}/exercise/{exercise}"),
        uid: format!("{module}/{lesson}"),
        order,
    })
}

fn parse_catalog() -> Option<Catalog> {
    let root: Value = serde_json::from_str(CATALOG_JSON).ok()?;
    let mut parsed = Catalog::default();
    let mut repeated_lessons = HashSet::new();
    let mut repeated_credits = HashSet::new();
    let mut order = 0;
    for module in root.as_array()? {
        let module_id = string(module, "id")?.to_string();
        let mut info = ModuleInfo {
            title: string(module, "title").unwrap_or_default().into(),
            version: string(module, "version").unwrap_or_default().into(),
            certificate: module
                .get("certificate")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            courses: Vec::new(),
        };
        for course in module.get("courses")?.as_array()? {
            let mut course_info = CourseInfo {
                id: string(course, "id").unwrap_or_default().into(),
                title: string(course, "title").unwrap_or_default().into(),
                project: course
                    .get("project")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                chapters: Vec::new(),
            };
            for chapter in course.get("chapters")?.as_array()? {
                let mut chapter_info = ChapterInfo {
                    id: string(chapter, "id").unwrap_or_default().into(),
                    lessons: Vec::new(),
                };
                for value in chapter.get("lessons")?.as_array()? {
                    let Some(official) = lesson(&module_id, value, order) else {
                        continue;
                    };
                    order += 1;
                    chapter_info.lessons.push(official.lesson.clone());
                    if parsed
                        .by_lesson
                        .insert(official.lesson.clone(), official.clone())
                        .is_some()
                    {
                        repeated_lessons.insert(official.lesson.clone());
                    }
                    if parsed
                        .by_credit
                        .insert(official.credit.clone(), official.clone())
                        .is_some()
                    {
                        repeated_credits.insert(official.credit.clone());
                    }
                    parsed
                        .by_uid
                        .insert(official.uid.clone(), official.lesson.clone());
                    parsed.lessons.push(official);
                }
                course_info.chapters.push(chapter_info);
            }
            info.courses.push(course_info);
        }
        parsed.modules.insert(module_id, info);
    }
    for key in repeated_lessons {
        parsed.by_lesson.remove(&key);
    }
    for key in repeated_credits {
        parsed.by_credit.remove(&key);
    }
    Some(parsed)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .try_into()
        .unwrap_or(u64::MAX)
}

fn op_id() -> String {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    // Operation IDs are idempotency keys. A temporary entropy failure should
    // never prevent a student from saving their local work.
    let mut bytes = [0u8; 16];
    let random = std::fs::File::open("/dev/urandom")
        .and_then(|mut file| std::io::Read::read_exact(&mut file, &mut bytes))
        .is_ok();
    if !random {
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let address = &time as *const u128 as usize as u64;
        let mut state = (time as u64)
            ^ ((time >> 64) as u64)
            ^ (std::process::id() as u64).rotate_left(17)
            ^ sequence.rotate_left(31)
            ^ address;
        for chunk in bytes.as_chunks_mut::<8>().0 {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15).rotate_left(5);
            let mut mixed = state;
            mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            chunk.copy_from_slice(&(mixed ^ (mixed >> 31)).to_ne_bytes());
        }
    }
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut id = String::with_capacity(32);
    for byte in bytes {
        id.push(HEX[(byte >> 4) as usize] as char);
        id.push(HEX[(byte & 15) as usize] as char);
    }
    id
}

fn op(kind: &str, key: &str, value: Value, at: u64) -> Value {
    json!({
        "id": op_id(),
        "kind": kind,
        "key": key,
        "value": value,
        "at": at,
    })
}

fn day_ms(day: NaiveDate) -> u64 {
    let Some(noon) = day.and_hms_opt(12, 0, 0) else {
        return now();
    };
    chrono::Local
        .from_local_datetime(&noon)
        .single()
        .map(|time| {
            // At extreme UTC offsets local noon can land on another UTC day.
            // Match the gateway's calendar label while keeping the local day.
            let start = noon.and_utc().timestamp_millis() - 43_200_000;
            time.timestamp_millis()
                .clamp(start, start + 86_399_999)
                .max(0) as u64
        })
        .unwrap_or_else(now)
}

pub fn diff(before: &Profile, after: &Profile) -> Vec<Value> {
    let catalog = catalog();
    let at = now();
    let mut ops = Vec::new();
    let before_goal = before.weekly_goal.min(7);
    let after_goal = after.weekly_goal.min(7);
    if before_goal != after_goal {
        ops.push(op("pref", "goal", json!(after_goal), at));
    }
    if before.large != after.large {
        ops.push(op("pref", "large", json!(after.large), at));
    }

    let mut passes = after
        .completed
        .iter()
        .filter(|(credit, _)| !before.completed.contains_key(*credit))
        .filter_map(|(credit, day)| {
            catalog
                .by_credit
                .get(credit)
                .map(|official| (official, *day))
        })
        .collect::<Vec<_>>();
    passes.sort_by_key(|(official, _)| official.order);
    for (official, day) in passes {
        ops.push(op(
            "pass",
            official.lesson.as_str(),
            json!({
                "exerciseId": official.exercise.as_str(),
                "revision": official.revision.as_str(),
            }),
            day_ms(day),
        ));
    }

    // Sync successful reviews separately from the immutable first pass.
    // A newly linked profile can contain several days of offline work.
    if after.history.len() > before.history.len() {
        let mut seen = before
            .history
            .iter()
            .filter(|entry| entry.2)
            .map(|(uid, day, _)| (uid, day))
            .collect::<BTreeSet<_>>();
        for (uid, day, passed) in &after.history {
            if !passed || !seen.insert((uid, day)) {
                continue;
            }
            let Some(official) = catalog
                .by_uid
                .get(uid)
                .and_then(|id| catalog.by_lesson.get(id))
            else {
                continue;
            };
            if !after
                .completed
                .get(&official.credit)
                .is_some_and(|first| first < day)
            {
                continue;
            }
            let Some(noon) = day.and_hms_opt(12, 0, 0) else {
                continue;
            };
            let Ok(at) = u64::try_from(noon.and_utc().timestamp_millis()) else {
                continue;
            };
            ops.push(op(
                "review",
                &official.lesson,
                json!({
                    "exerciseId": official.exercise, "revision": official.revision,
                }),
                at,
            ));
        }
    }

    let drafts = before
        .drafts
        .keys()
        .chain(after.drafts.keys())
        .collect::<BTreeSet<_>>();
    for credit in drafts {
        let old = before.drafts.get(credit);
        let new = after.drafts.get(credit);
        if old == new {
            continue;
        }
        let Some(official) = catalog.by_credit.get(credit) else {
            continue;
        };
        let text = new.cloned().unwrap_or_default();
        if text.len() > MAX_VALUE {
            continue;
        }
        let value = json!({
            "text": text,
            "exerciseId": official.exercise.as_str(),
            "revision": official.revision.as_str(),
            "base": "",
        });
        if serde_json::to_vec(&value)
            .map(|bytes| bytes.len() > MAX_VALUE)
            .unwrap_or(true)
        {
            continue;
        }
        ops.push(op("draft", official.lesson.as_str(), value, at));
    }
    ops
}

/// An open field keeps its own buffer when a sync replaces the profile.
/// Route subsequent keystrokes to one private copy until the lesson reopens.
#[derive(Clone, Debug, Default)]
pub struct OpenDraft {
    alternate: Option<String>,
}

impl OpenDraft {
    pub fn observe(&mut self, credit: &str, before: &Profile, after: &Profile) -> bool {
        if before.drafts.get(credit) == after.drafts.get(credit) {
            return false;
        }
        self.alternate.get_or_insert_with(op_id);
        true
    }

    pub fn edit(
        &self,
        profile: &mut Profile,
        module: &crate::Module,
        lesson: &crate::Lesson,
        text: String,
    ) -> bool {
        let Some(id) = &self.alternate else {
            profile.set_draft(module, lesson, text);
            return false;
        };
        profile.draft_conflicts.insert(
            id.clone(),
            DraftConflict {
                credit: module.credit(lesson),
                lesson: lesson.id.clone(),
                text,
                from_device: true,
            },
        );
        true
    }
}

/// Device imports are private until a learner explicitly chooses the imported text.
pub fn preserve_device_draft(profile: &mut Profile, credit: &str, text: &str) {
    if profile
        .draft_conflicts
        .values()
        .any(|existing| existing.credit == credit && existing.text == text)
    {
        return;
    }
    let lesson = catalog()
        .by_credit
        .get(credit)
        .map_or(credit, |entry| &entry.lesson);
    profile.draft_conflicts.insert(
        op_id(),
        DraftConflict {
            lesson: lesson.to_owned(),
            credit: credit.to_owned(),
            text: text.to_owned(),
            from_device: true,
        },
    );
}

/// Return the snapshot and operation to persist in a single store transaction.
/// Keeping the current version still needs an explicit cloud resolution.
pub fn resolve_draft(profile: &Profile, id: &str, restore: bool) -> Result<(Profile, Vec<Value>)> {
    let mut next = profile.clone();
    if next.draft_choices.contains_key(id) {
        bail!("Waiting for the previous choice to sync");
    }
    let copy = next
        .draft_conflicts
        .get(id)
        .ok_or_else(|| anyhow!("Draft already reviewed"))?;
    if restore {
        if copy.text.is_empty() {
            next.drafts.remove(&copy.credit);
        } else {
            next.drafts.insert(copy.credit.clone(), copy.text.clone());
        }
    }
    if copy.from_device {
        let edits = diff(profile, &next);
        if profile.drafts != next.drafts
            && catalog().by_credit.contains_key(&copy.credit)
            && edits.is_empty()
        {
            bail!("Draft too large for sync. Export it before continuing.");
        }
        next.draft_conflicts.remove(id);
        return Ok((next, edits));
    }
    let official = catalog()
        .by_credit
        .get(&copy.credit)
        .ok_or_else(|| anyhow!("Lesson unavailable. Export the draft first."))?;
    let value = json!({
        "exerciseId": official.exercise, "revision": official.revision,
        "text": next.drafts.get(&copy.credit).map_or("", String::as_str),
        "base":"", "resolves":[id],
    });
    let edit = op("draft", &official.lesson, value, now());
    next.draft_choices
        .insert(id.to_owned(), required(&edit, "id")?.to_owned());
    Ok((next, vec![edit]))
}

pub(super) fn valid_resolutions(ids: &Value) -> bool {
    ids.as_array().is_some_and(|list| {
        (1..=32).contains(&list.len()) && list.iter().all(|v| v.as_str().is_some_and(valid_op_id))
    })
}

enum Change {
    Pass(OfficialLesson, NaiveDate),
    Review(OfficialLesson, NaiveDate),
    Recall(OfficialLesson),
    Draft(OfficialLesson, String),
    Conflict(String, DraftConflict),
    Goal(u8),
    Large(bool),
}

fn required<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    string(value, key).ok_or_else(|| anyhow!("sync op missing string field {key}"))
}

fn timestamp(op: &Value) -> Result<i64> {
    let at = op
        .get("at")
        .and_then(Value::as_i64)
        .ok_or_else(|| anyhow!("sync op missing epoch millisecond timestamp"))?;
    if !(0..=MAX_SAFE_INTEGER).contains(&at) {
        bail!("sync op timestamp must be a nonnegative safe integer");
    }
    Ok(at)
}

use super::valid_op_id;

fn valid_key(key: &str) -> bool {
    let mut bytes = key.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_alphanumeric())
        && key.len() <= 180
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b":._-".contains(&byte))
}

fn exact_keys(value: &Value, keys: &[&str]) -> bool {
    value.as_object().is_some_and(|object| {
        object.len() == keys.len() && keys.iter().all(|key| object.contains_key(*key))
    })
}

fn date(at: i64) -> Result<NaiveDate> {
    chrono::DateTime::<chrono::Utc>::from_timestamp_millis(at)
        .map(|time| time.with_timezone(&chrono::Local).date_naive())
        .ok_or_else(|| anyhow!("sync op timestamp is out of range"))
}

fn exact(official: &OfficialLesson, value: &Value) -> Result<bool> {
    Ok(required(value, "exerciseId")? == official.exercise.as_str()
        && required(value, "revision")? == official.revision.as_str())
}

fn change(op: &Value, catalog: &Catalog) -> Result<Option<Change>> {
    let Some(object) = op.as_object() else {
        bail!("sync op must be an object");
    };
    if object.len() != 5 {
        bail!("sync op has unexpected fields");
    }
    if !valid_op_id(required(op, "id")?) {
        bail!("sync op id must be random hex or a UUID");
    }
    let kind = required(op, "kind")?;
    if !matches!(
        kind,
        "pass" | "review" | "recall" | "verified" | "draft" | "conflict" | "pref"
    ) {
        return Ok(None);
    }
    let key = required(op, "key")?;
    if !valid_key(key) {
        bail!("sync op key is invalid");
    }
    let at = timestamp(op)?;
    let value = op
        .get("value")
        .ok_or_else(|| anyhow!("sync op missing value"))?;
    match kind {
        "pass" | "review" | "recall" => {
            if !exact_keys(value, &["exerciseId", "revision"]) {
                bail!("pass value has unexpected fields");
            }
            let Some(official) = catalog.by_lesson.get(key) else {
                return Ok(None);
            };
            if !exact(official, value)? {
                return Ok(None);
            }
            if kind == "recall" {
                if at != 0 {
                    bail!("recall markers must be undated");
                }
                return Ok(Some(Change::Recall(official.clone())));
            }
            if kind == "review" {
                let day = chrono::DateTime::from_timestamp_millis(at)
                    .filter(|_| at % 86_400_000 == 43_200_000)
                    .ok_or_else(|| anyhow!("invalid review date"))?
                    .date_naive();
                return Ok(Some(Change::Review(official.clone(), day)));
            }
            Ok(Some(Change::Pass(official.clone(), date(at)?)))
        }
        "verified" => Ok(None),
        "conflict" => {
            let Some(official) = catalog.by_lesson.get(key) else {
                return Ok(None);
            };
            if !exact(official, value)? {
                return Ok(None);
            }
            let text = required(value, "text")?;
            if text.len() > MAX_VALUE {
                bail!("conflicting draft exceeds 96 KiB");
            }
            Ok(Some(Change::Conflict(
                required(op, "id")?.to_owned(),
                DraftConflict {
                    lesson: key.to_owned(),
                    credit: official.credit.clone(),
                    text: text.to_owned(),
                    from_device: false,
                },
            )))
        }
        "draft" => {
            if !exact_keys(value, &["exerciseId", "revision", "text"])
                && !exact_keys(value, &["base", "exerciseId", "revision", "text"])
                && !(exact_keys(
                    value,
                    &["base", "exerciseId", "revision", "text", "resolves"],
                ) && valid_resolutions(&value["resolves"]))
            {
                bail!("draft value has unexpected fields");
            }
            if serde_json::to_vec(value)?.len() > MAX_VALUE {
                bail!("draft value exceeds 96 KiB");
            }
            let Some(official) = catalog.by_lesson.get(key) else {
                return Ok(None);
            };
            if !exact(official, value)? {
                return Ok(None);
            }
            if let Some(base) = value.get("base") {
                let base = base
                    .as_str()
                    .ok_or_else(|| anyhow!("draft base must be a string"))?;
                if !base.is_empty() && !valid_op_id(base) {
                    bail!("draft base is invalid");
                }
            }
            let text = required(value, "text")?;
            Ok(Some(Change::Draft(official.clone(), text.into())))
        }
        "pref" => match key {
            "goal" => {
                let goal = value
                    .as_u64()
                    .ok_or_else(|| anyhow!("goal preference must be a number"))?;
                if goal > 7 {
                    bail!("goal preference must be 0 through 7");
                }
                Ok(Some(Change::Goal(goal as u8)))
            }
            "large" => {
                let large = value
                    .as_bool()
                    .ok_or_else(|| anyhow!("large preference must be a boolean"))?;
                Ok(Some(Change::Large(large)))
            }
            _ => Ok(None),
        },
        _ => Ok(None),
    }
}

fn completed(catalog: &Catalog, p: &Profile, lesson: &str) -> bool {
    catalog
        .by_lesson
        .get(lesson)
        .is_some_and(|official| p.completed.contains_key(&official.credit))
}

fn derive_certificate(p: &mut Profile, catalog: &Catalog, id: &str, module: &ModuleInfo) {
    if module.certificate {
        let credits = module
            .courses
            .iter()
            .flat_map(|course| &course.chapters)
            .flat_map(|chapter| &chapter.lessons)
            .map(|lesson| {
                catalog
                    .by_lesson
                    .get(lesson)
                    .map(|official| &official.credit)
            });
        p.award_certificate(id, &module.title, &module.version, credits);
    }
}

/// Two incomplete profiles can together contain every credit for a path.
pub fn reconcile_certificates(p: &mut Profile) {
    let catalog = catalog();
    for (id, module) in &catalog.modules {
        derive_certificate(p, catalog, id, module);
    }
}

fn derive_awards(p: &mut Profile, catalog: &Catalog, module_id: &str) {
    let Some(module) = catalog.modules.get(module_id) else {
        return;
    };
    for course in &module.courses {
        for chapter in &course.chapters {
            if chapter
                .lessons
                .iter()
                .all(|lesson| completed(catalog, p, lesson))
            {
                p.chests
                    .insert(format!("{module_id}/chapter/{}", chapter.id));
            }
        }
        if course
            .chapters
            .iter()
            .flat_map(|chapter| &chapter.lessons)
            .all(|lesson| completed(catalog, p, lesson))
        {
            let key = format!("{module_id}/course/{}", course.id);
            if course.project {
                p.projects.insert(key.clone());
            } else {
                p.courses.insert(key.clone());
            }
            p.course_titles
                .entry(key)
                .or_insert_with(|| course.title.clone());
        }
    }
    derive_certificate(p, catalog, module_id, module);
}

fn record_success(p: &mut Profile, official: &OfficialLesson, day: NaiveDate) {
    p.days.insert(day);
    // A delayed review can fill a gap in an existing streak.
    let mut end = day;
    while let Some(next) = end.succ_opt().filter(|date| p.days.contains(date)) {
        end = next;
    }
    p.record = p.record.max(p.streak(end));

    // A date-only import can't establish that a same-day retry was resolved.
    let insert_at = p
        .history
        .iter()
        .position(|(uid, date, _)| uid == &official.uid && *date >= day)
        .unwrap_or(p.history.len());
    p.history
        .insert(insert_at, (official.uid.clone(), day, true));
    if p.missed
        .get(&official.uid)
        .is_some_and(|miss| miss.date >= day)
    {
        return;
    }
    p.missed.remove(&official.uid);
    p.schedule_review(&official.credit, &official.uid);
}

fn apply_pass(
    p: &mut Profile,
    catalog: &Catalog,
    official: &OfficialLesson,
    day: NaiveDate,
    record_history: bool,
) {
    p.completed
        .entry(official.credit.clone())
        .and_modify(|first| *first = (*first).min(day))
        .or_insert(day);
    p.points
        .entry(official.credit.clone())
        .or_insert(official.xp);
    if record_history {
        record_success(p, official, day);
    }
    if matches!(official.kind.as_str(), "py" | "js" | "ts" | "sql") {
        p.coding.insert(official.credit.clone());
    }
    derive_awards(p, catalog, &official.module);
}

pub fn apply(p: &mut Profile, changes: &[Value]) -> Result<()> {
    let catalog = catalog();
    let changes = changes
        .iter()
        .map(|op| change(op, catalog))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    for change in changes {
        match change {
            Change::Pass(official, day) => {
                let record_history = !p
                    .history
                    .iter()
                    .any(|(lesson, date, pass)| lesson == &official.uid && *date == day && *pass);
                apply_pass(p, catalog, &official, day, record_history);
            }
            Change::Recall(official) => {
                if p.completed.contains_key(&official.credit) {
                    p.recalled.insert(official.uid);
                }
            }
            Change::Review(official, day) => {
                if p.completed.contains_key(&official.credit)
                    && !p
                        .history
                        .iter()
                        .any(|(uid, d, pass)| uid == &official.uid && *d == day && *pass)
                {
                    record_success(p, &official, day);
                }
            }
            Change::Draft(official, text) => {
                if text.is_empty() {
                    p.drafts.remove(&official.credit);
                } else {
                    p.drafts.insert(official.credit.clone(), text);
                }
            }
            Change::Conflict(id, copy) => {
                p.draft_conflicts.insert(id, copy);
            }
            Change::Goal(goal) => p.weekly_goal = goal,
            Change::Large(large) => p.large = large,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn official() -> OfficialLesson {
        catalog().lessons[0].clone()
    }

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 15).unwrap()
    }

    fn at() -> i64 {
        day_ms(day()) as i64
    }

    #[test]
    fn pass_preserves_local_and_gateway_calendar_dates() -> Result<()> {
        let stamp = day_ms(day()) as i64;
        assert_eq!(date(stamp)?, day());
        assert_eq!(
            chrono::DateTime::from_timestamp_millis(stamp)
                .unwrap()
                .date_naive(),
            day()
        );
        Ok(())
    }

    fn pass(official: &OfficialLesson) -> Value {
        json!({
            "id":"0123456789abcdef",
            "kind":"pass",
            "key":official.lesson.as_str(),
            "value":{"exerciseId":official.exercise.as_str(),"revision":official.revision.as_str()},
            "at":at(),
        })
    }

    #[test]
    fn earlier_offline_pass_reconstructs_first_credit_without_duplicate_xp() -> Result<()> {
        let official = official();
        let later = day().succ_opt().unwrap();
        let mut late_pass = pass(&official);
        late_pass["at"] = json!(day_ms(later));
        let mut p = Profile::default();
        apply(&mut p, &[late_pass])?;
        apply(&mut p, &[pass(&official)])?;
        assert_eq!(p.completed[&official.credit], day());
        assert_eq!(p.xp(), usize::from(official.xp));
        assert_eq!(p.streak(later), 2);
        assert_eq!(
            p.reviews[&official.credit],
            (later + chrono::Days::new(2), 2)
        );
        Ok(())
    }

    #[test]
    fn delayed_pass_uses_latest_first_pass_and_keeps_issued_edition() -> Result<()> {
        let pending = official();
        let module = &catalog().modules[&pending.module];
        let latest = day().succ_opt().unwrap();
        let mut p = Profile::default();
        for lesson in &catalog().lessons {
            if lesson.module == pending.module && lesson.credit != pending.credit {
                p.completed.insert(lesson.credit.clone(), latest);
            }
        }
        reconcile_certificates(&mut p);
        assert!(!p.credentials.contains_key(&pending.module));
        apply(&mut p, &[pass(&pending)])?;
        assert_eq!(p.credentials[&pending.module], latest);
        assert_eq!(
            p.certificate_titles[&pending.module],
            format!("{}   ·   v{}", module.title, module.version)
        );

        p.certificate_titles
            .insert(pending.module.clone(), "Original edition".into());
        let mut repeat = pass(&pending);
        repeat["at"] = json!(day_ms(latest.succ_opt().unwrap()));
        apply(&mut p, &[repeat])?;
        reconcile_certificates(&mut p);
        assert_eq!(p.credentials[&pending.module], latest);
        assert_eq!(p.certificate_titles[&pending.module], "Original edition");
        Ok(())
    }

    #[test]
    fn diff_emits_official_pass_in_catalog_order_without_custom_credits() {
        let first = official();
        let second = catalog()
            .lessons
            .iter()
            .find(|lesson| lesson.order > first.order)
            .unwrap()
            .clone();
        let before = Profile::default();
        let mut after = before.clone();
        after.completed.insert(second.credit.clone(), day());
        after.completed.insert(first.credit.clone(), day());
        after
            .completed
            .insert("example.org/exercise/custom".into(), day());
        let ops = diff(&before, &after);
        let passes = ops
            .iter()
            .filter(|op| op["kind"] == "pass")
            .collect::<Vec<_>>();
        assert_eq!(passes.len(), 2);
        assert_eq!(passes[0]["key"], first.lesson.as_str());
        assert_eq!(passes[1]["key"], second.lesson.as_str());
        assert_eq!(passes[0]["value"]["exerciseId"], first.exercise.as_str());
        assert_eq!(passes[0]["value"]["revision"], first.revision.as_str());
        assert!(passes[0]["id"].as_str().unwrap().len() >= 32);
    }

    #[test]
    fn diff_keeps_repeat_practice_passes_local_to_history() {
        let official = official();
        let mut before = Profile::default();
        before.completed.insert(official.credit.clone(), day());
        before.history.push((official.uid.clone(), day(), true));
        let mut after = before.clone();
        after.history.push((official.uid.clone(), day(), true));
        let ops = diff(&before, &after);
        assert!(ops.iter().all(|op| op["kind"] != "pass"));
    }

    #[test]
    fn reviews_sync_once_without_reissuing_credit() -> Result<()> {
        let lesson = official();
        let mut first = Profile::default();
        apply(&mut first, &[pass(&lesson)])?;
        let tomorrow = day().succ_opt().unwrap();
        let mut local = first.clone();
        local.history.push((lesson.uid.clone(), tomorrow, false));
        assert_eq!(local.daily_stars(tomorrow), 0);
        assert!(diff(&first, &local).is_empty());
        for _ in 0..2 {
            local.history.push((lesson.uid.clone(), tomorrow, true));
        }
        let changes = diff(&first, &local);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0]["kind"], "review");
        assert_eq!(changes[0]["at"].as_u64().unwrap() % 86_400_000, 43_200_000);
        let mut other = Profile::default();
        apply(&mut other, &changes)?;
        assert_eq!(other.xp(), 0);
        assert!(other.history.is_empty());
        let mut retry = first.clone();
        retry.history.push((lesson.uid.clone(), tomorrow, false));
        retry.missed.insert(
            lesson.uid.clone(),
            crate::progress::MissedEvidence {
                exercise: lesson.credit.clone(),
                digest: "local".into(),
                date: tomorrow,
            },
        );
        retry.reviews.insert(lesson.credit.clone(), (tomorrow, 0));
        apply(&mut retry, &changes)?;
        assert!(!retry.history.last().unwrap().2);
        assert!(retry.missed.contains_key(&lesson.uid));
        assert_eq!(retry.reviews[&lesson.credit], (tomorrow, 0));
        assert_eq!(retry.daily_stars(tomorrow), 1);

        other = first.clone();
        apply(&mut other, &changes)?;
        apply(&mut other, &changes)?;
        assert_eq!(other.xp(), first.xp());
        assert_eq!(other.completed, first.completed);
        assert_eq!(other.history.len(), 2);
        assert_eq!(other.streak(tomorrow), 2);
        assert_eq!(other.daily_stars(tomorrow), 1);
        assert_eq!(other.daily_stars(tomorrow.succ_opt().unwrap()), 0);
        for id in ["b", "c", "d"] {
            other.history.push((id.into(), tomorrow, true))
        }
        assert_eq!(other.daily_stars(tomorrow), 3);
        Ok(())
    }

    #[test]
    fn undated_recall_can_only_advance_an_existing_lesson_once() -> Result<()> {
        let lesson = official();
        let mut p = Profile::default();
        let mut marker = pass(&lesson);
        marker["kind"] = json!("recall");
        marker["at"] = json!(0);
        apply(&mut p, &[marker.clone()])?;
        assert!(p.recalled.is_empty());
        apply(&mut p, &[pass(&lesson)])?;
        let before = p.clone();
        apply(&mut p, &[marker.clone(), marker])?;
        assert_eq!(p.history, before.history);
        assert_eq!(p.xp(), before.xp());
        let j = crate::achievements::Journey::from_profile(&p, day());
        assert_eq!(j.stars, 1);
        assert_eq!(j.medals.tracks[8].count, 1);
        assert_eq!(j.quests[2].count, 0);
        assert!(diff(&before, &p).is_empty());
        Ok(())
    }

    #[test]
    fn offline_review_survives_restart_and_closes_a_streak_gap() -> Result<()> {
        use crate::cloud::store;
        let dir = tempfile::tempdir()?;
        let actor = "a".repeat(64);
        let lesson = official();
        let mut first = Profile::default();
        apply(&mut first, &[pass(&lesson)])?;
        let second = day().succ_opt().unwrap();
        let third = second.succ_opt().unwrap();
        let mut offline = first.clone();
        record_success(&mut offline, &lesson, second);
        let ops = diff(&first, &offline);
        store::save(dir.path(), &actor, &offline, &ops)?;
        let restored = store::load(dir.path(), &actor)?.unwrap();
        assert_eq!(restored.daily_stars(second), 1);
        let (cursor, pending) = store::pending(dir.path(), &actor)?;
        assert_eq!(cursor, 0);
        assert_eq!(pending, ops);
        let mut other = first;
        record_success(&mut other, &lesson, third);
        assert_eq!(other.record, 1);
        apply(&mut other, &pending)?;
        assert_eq!(other.record, 3);
        assert_eq!(
            other.reviews[&lesson.credit],
            (third.succ_opt().unwrap(), 2)
        );
        assert_eq!(other.xp(), restored.xp());
        store::commit(
            dir.path(),
            &actor,
            &restored,
            &json!({
                "cursor": 2, "changes": pending, "acked": [ops[0]["id"]], "rejected": [], "more": false,
            }),
        )?;
        assert_eq!(store::pending(dir.path(), &actor)?, (2, vec![]));
        Ok(())
    }

    #[test]
    fn official_ops_roundtrip_progress_drafts_and_preferences() -> Result<()> {
        let official = official();
        let before = Profile::default();
        let mut local = before.clone();
        local.weekly_goal = 4;
        local.large = true;
        local.completed.insert(official.credit.clone(), day());
        local.points.insert(official.credit.clone(), official.xp);
        local.history.push((official.uid.clone(), day(), true));
        local
            .drafts
            .insert(official.credit.clone(), "roundtrip".into());
        let ops = diff(&before, &local);
        let mut restored = Profile::default();
        apply(&mut restored, &ops)?;
        assert_eq!(restored.completed.get(&official.credit), Some(&day()));
        assert_eq!(restored.points.get(&official.credit), Some(&official.xp));
        assert_eq!(
            restored.drafts.get(&official.credit).map(String::as_str),
            Some("roundtrip")
        );
        assert_eq!(restored.weekly_goal, 4);
        assert!(restored.large);
        assert_eq!(
            restored
                .history
                .iter()
                .filter(|(uid, date, pass)| { uid == &official.uid && *date == day() && *pass })
                .count(),
            1
        );
        Ok(())
    }

    #[test]
    fn diff_emits_prefs_and_draft_tombstones_only_for_official_exercises() {
        let official = official();
        let mut before = Profile {
            weekly_goal: 2,
            ..Default::default()
        };
        before.drafts.insert(official.credit.clone(), "old".into());
        before
            .drafts
            .insert("custom/exercise/x".into(), "custom".into());
        let mut after = before.clone();
        after.weekly_goal = 5;
        after.large = true;
        after.drafts.remove(&official.credit);
        after
            .drafts
            .insert("custom/exercise/y".into(), "custom".into());
        let ops = diff(&before, &after);
        assert!(
            ops.iter()
                .any(|op| op["kind"] == "pref" && op["key"] == "goal" && op["value"] == 5)
        );
        assert!(
            ops.iter()
                .any(|op| op["kind"] == "pref" && op["key"] == "large" && op["value"] == true)
        );
        let drafts = ops
            .iter()
            .filter(|op| op["kind"] == "draft")
            .collect::<Vec<_>>();
        assert_eq!(drafts.len(), 1);
        assert_eq!(drafts[0]["key"], official.lesson.as_str());
        assert_eq!(drafts[0]["value"]["text"], "");
    }

    #[test]
    fn apply_pass_derives_credit_history_and_xp_once() -> Result<()> {
        let official = official();
        let mut p = Profile::default();
        let change = pass(&official);
        apply(&mut p, std::slice::from_ref(&change))?;
        apply(&mut p, &[change])?;
        assert_eq!(p.completed.get(&official.credit), Some(&day()));
        assert_eq!(p.points.get(&official.credit), Some(&official.xp));
        assert_eq!(p.xp(), usize::from(official.xp));
        assert_eq!(
            p.history
                .iter()
                .filter(|(uid, date, pass)| uid == &official.uid && *date == day() && *pass)
                .count(),
            1
        );
        assert!(p.days.contains(&day()));
        assert!(p.reviews.contains_key(&official.credit));
        Ok(())
    }

    #[test]
    fn apply_preserves_existing_credit_and_does_not_duplicate_xp() -> Result<()> {
        let official = official();
        let first = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        let mut p = Profile::default();
        p.completed.insert(official.credit.clone(), first);
        p.points.insert(official.credit.clone(), official.xp);
        apply(&mut p, &[pass(&official)])?;
        assert_eq!(p.completed.get(&official.credit), Some(&first));
        assert_eq!(p.points.get(&official.credit), Some(&official.xp));
        assert_eq!(p.xp(), usize::from(official.xp));
        Ok(())
    }

    #[test]
    fn apply_rejects_nonofficial_or_mismatched_passes_closed() -> Result<()> {
        let official = official();
        let mut p = Profile::default();
        let mut wrong = pass(&official);
        wrong["value"]["exerciseId"] = json!("wrong-exercise");
        apply(&mut p, &[wrong])?;
        let unknown = json!({
            "id":"fedcba9876543210",
            "kind":"pass",
            "key":"unknown-lesson",
            "value":{"exerciseId":"x","revision":"y"},
            "at":at(),
        });
        apply(&mut p, &[unknown])?;
        let mut verified = pass(&official);
        verified["id"] = json!("0123456789abcdef0123456789abcdef");
        verified["kind"] = json!("verified");
        apply(&mut p, &[verified])?;
        assert!(p.completed.is_empty() && p.points.is_empty() && p.history.is_empty());
        Ok(())
    }

    #[test]
    fn apply_drafts_uses_server_order_exact_revisions_and_empty_tombstones() -> Result<()> {
        let official = official();
        let mut p = Profile::default();
        let draft = |id: &str, text: &str, revision: &str| {
            json!({
                "id":id,
                "kind":"draft",
                "key":official.lesson.as_str(),
                "value":{"text":text,"exerciseId":official.exercise.as_str(),"revision":revision},
                "at":at(),
            })
        };
        apply(
            &mut p,
            &[
                draft("aaaa1111aaaa1111", "first", &official.revision),
                draft("bbbb2222bbbb2222", "second", &official.revision),
            ],
        )?;
        assert_eq!(
            p.drafts.get(&official.credit).map(String::as_str),
            Some("second")
        );
        apply(
            &mut p,
            &[draft("cccc3333cccc3333", "stale", "wrong-revision")],
        )?;
        assert_eq!(
            p.drafts.get(&official.credit).map(String::as_str),
            Some("second")
        );
        let mut conflict = draft("eeee5555eeee5555", "conflict", &official.revision);
        conflict["kind"] = json!("conflict");
        apply(&mut p, &[conflict])?;
        assert_eq!(
            p.drafts.get(&official.credit).map(String::as_str),
            Some("second")
        );
        apply(&mut p, &[draft("dddd4444dddd4444", "", &official.revision)])?;
        assert!(!p.drafts.contains_key(&official.credit));
        Ok(())
    }

    #[test]
    fn apply_preferences_and_validates_malformed_ops() -> Result<()> {
        let mut p = Profile::default();
        let ops = [
            json!({"id":"aaaaaaaaaaaaaaaa","kind":"pref","key":"goal","value":6,"at":at()}),
            json!({"id":"bbbbbbbbbbbbbbbb","kind":"pref","key":"large","value":true,"at":at()}),
        ];
        apply(&mut p, &ops)?;
        assert_eq!(p.weekly_goal, 6);
        assert!(p.large);
        let bad = json!({"id":"cccccccccccccccc","kind":"pref","key":"goal","value":8,"at":at()});
        assert!(apply(&mut p, &[bad]).is_err());
        assert_eq!(p.weekly_goal, 6);
        Ok(())
    }
}
