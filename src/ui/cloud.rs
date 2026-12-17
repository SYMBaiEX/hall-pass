use super::*;
use hall_pass::cloud::{bridge, store, transport};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const SYNC_SECONDS: u64 = 15;

pub(super) struct ProfileSynced;
impl EventEmitter<ProfileSynced> for Hall {}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CloudAct {
    SignIn,
    StayLocal,
    SignOut,
    SyncNow,
    OpenLab,
    Merge,
    KeepSeparate,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct CloudPrefs {
    seen_setup: bool,
    #[serde(alias = "merge_declined")]
    merge_decided: BTreeSet<String>,
}

impl CloudPrefs {
    fn path() -> PathBuf {
        home().join("cloud-ui.json")
    }
    fn load() -> Self {
        std::fs::read(Self::path())
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }
    fn save(&self) -> anyhow::Result<()> {
        atomic(&Self::path(), &serde_json::to_vec(self)?)
    }
}

#[derive(Clone, Debug)]
pub(super) struct MergePrompt {
    actor: String,
    local: Profile,
    cloud: Option<Profile>,
    fresh: bool,
}

#[derive(Clone, Debug)]
pub(super) enum PendingSwitch {
    Cloud {
        actor: String,
        profile: Profile,
    },
    Local {
        profile: Profile,
        error: Option<String>,
    },
}

#[derive(Clone, Debug)]
pub(super) struct CloudUi {
    bootstrapped: bool,
    booting: bool,
    pub(super) account: Option<transport::Account>,
    pub(super) active_actor: String,
    saved_profile: Option<Profile>,
    pending_switch: Option<PendingSwitch>,
    merge: Option<MergePrompt>,
    prefs: CloudPrefs,
    signing_in: bool,
    signing_out: bool,
    syncing: bool,
    dirty: bool,
    generation: u64,
    pending_ops: usize,
    rejected_ops: usize,
    error: Option<String>,
    local_store_error: Option<String>,
    last_attempt: Option<Instant>,
}

impl CloudUi {
    pub(super) fn new(profile: &Profile) -> Self {
        Self {
            bootstrapped: false,
            booting: false,
            account: None,
            active_actor: "local".into(),
            saved_profile: Some(profile.clone()),
            pending_switch: None,
            merge: None,
            prefs: CloudPrefs::default(),
            signing_in: false,
            signing_out: false,
            syncing: false,
            dirty: false,
            generation: 0,
            pending_ops: 0,
            rejected_ops: 0,
            error: None,
            local_store_error: None,
            last_attempt: None,
        }
    }
    fn setup_visible(&self) -> bool {
        self.bootstrapped && !self.prefs.seen_setup && self.account.is_none() && !cloud_bypass()
    }
    pub(super) fn using_cloud(&self) -> bool {
        self.active_actor != "local"
    }
    fn signed_in_here(&self) -> bool {
        self.account
            .as_ref()
            .is_some_and(|account| account.actor == self.active_actor)
    }
    fn status(&self) -> String {
        if offline() {
            return "Offline mode · cloud sync paused.".into();
        }
        if let Some(error) = &self.error {
            return format!("Cloud needs attention · {error}");
        }
        if self.signing_in {
            return "Opening the secure Hall Pass sign-in page…".into();
        }
        if self.signing_out {
            return "Signing out…".into();
        }
        if self.syncing {
            return "Syncing progress…".into();
        }
        let Some(account) = &self.account else {
            return "Local only · progress stays in progress.json on this device.".into();
        };
        if account.actor != self.active_actor {
            return "Signed in · choose whether to merge this device’s progress.".into();
        }
        if self.rejected_ops > 0 {
            return format!(
                "Synced · {} kept locally because the server rejected them.",
                count(self.rejected_ops, "edit", "edits")
            );
        }
        if self.dirty || self.pending_ops > 0 {
            return format!(
                "Waiting to sync {}.",
                count(self.pending_ops.max(1), "change", "changes")
            );
        }
        format!("Synced with Hall Pass Cloud as {}.", account.name)
    }
}

fn cloud_dir() -> PathBuf {
    home().join("cloud")
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .try_into()
        .unwrap_or(u64::MAX)
}

fn cloud_bypass() -> bool {
    offline()
        || home().join(".test-profile").is_file()
        || std::env::var_os("HALL_PASS_SMOKE").is_some()
}

fn same_profile(a: &Profile, b: &Profile) -> bool {
    serde_json::to_vec(a).ok() == serde_json::to_vec(b).ok()
}

fn merge_profiles(cloud: &Profile, local: &Profile) -> Profile {
    if same_profile(cloud, &Profile::default()) {
        return local.clone();
    }
    let mut merged = cloud.clone();
    if merged.name.is_empty() {
        merged.name = local.name.clone();
    }
    let default_goal = hall_pass::progress::default_goal();
    if [0, default_goal].contains(&merged.weekly_goal)
        && ![0, default_goal].contains(&local.weekly_goal)
    {
        merged.weekly_goal = local.weekly_goal;
    }
    merged.large |= local.large;
    for (key, value) in &local.completed {
        merged.completed.entry(key.clone()).or_insert(*value);
    }
    for (key, value) in &local.points {
        merged.points.entry(key.clone()).or_insert(*value);
    }
    merged.days.extend(local.days.iter().copied());
    merged.bookmarks.extend(local.bookmarks.iter().cloned());
    for (key, value) in &local.notes {
        merged
            .notes
            .entry(key.clone())
            .or_insert_with(|| value.clone());
    }
    for (key, value) in &local.drafts {
        merged
            .drafts
            .entry(key.clone())
            .or_insert_with(|| value.clone());
    }
    for (key, value) in &local.experiments {
        merged
            .experiments
            .entry(key.clone())
            .or_insert_with(|| value.clone());
    }
    for (key, value) in &local.portfolios {
        merged
            .portfolios
            .entry(key.clone())
            .or_insert_with(|| value.clone());
    }
    for (key, value) in &local.reviews {
        merged.reviews.entry(key.clone()).or_insert(*value);
    }
    let mut seen = merged.history.iter().cloned().collect::<BTreeSet<_>>();
    for entry in &local.history {
        if seen.insert(entry.clone()) {
            merged.history.push(entry.clone());
        }
    }
    merged.history.sort_by_key(|(_, date, _)| *date);
    for (key, value) in &local.missed {
        merged
            .missed
            .entry(key.clone())
            .or_insert_with(|| value.clone());
    }
    for (key, value) in &local.credentials {
        merged.credentials.entry(key.clone()).or_insert(*value);
    }
    merged.record = merged.record.max(local.record);
    merged.coding.extend(local.coding.iter().cloned());
    merged.courses.extend(local.courses.iter().cloned());
    merged.projects.extend(local.projects.iter().cloned());
    merged.chests.extend(local.chests.iter().cloned());
    for (key, value) in &local.certificate_titles {
        merged
            .certificate_titles
            .entry(key.clone())
            .or_insert_with(|| value.clone());
    }
    for (key, value) in &local.course_titles {
        merged
            .course_titles
            .entry(key.clone())
            .or_insert_with(|| value.clone());
    }
    merged
}

fn merge_ops(cloud: &Profile, local: &Profile) -> Vec<Value> {
    bridge::diff(cloud, &merge_profiles(cloud, local))
}

fn import_local_store(local: &Profile) -> anyhow::Result<()> {
    let dir = cloud_dir();
    let stored = store::load(&dir, "local")?;
    if stored.as_ref().is_some_and(|old| same_profile(old, local)) {
        return Ok(());
    }
    store::save(&dir, "local", local, &[])
}

struct Boot {
    prefs: CloudPrefs,
    account: Option<transport::Account>,
    account_error: Option<String>,
    cloud_profile: Option<Profile>,
    cloud_error: Option<String>,
    migration_error: Option<String>,
    local: Profile,
    merge_needed: bool,
}

fn load_boot() -> Boot {
    let prefs = CloudPrefs::load();
    let local_result = Profile::load(&home().join("progress.json"));
    let local_ok = local_result.is_ok();
    let local = local_result.unwrap_or_default();
    let migration_error = if local_ok {
        import_local_store(&local).err().map(|e| format!("{e:#}"))
    } else {
        None
    };
    let (account, account_error) = if offline() {
        (None, None)
    } else {
        match transport::current() {
            Ok(account) => (account, None),
            Err(e) => (None, Some(format!("{e:#}"))),
        }
    };
    let mut cloud_profile = None;
    let mut cloud_error = None;
    let mut merge_needed = false;
    if let Some(account) = &account {
        match store::load(&cloud_dir(), &account.actor) {
            Ok(profile) => {
                cloud_profile = profile;
                let base = cloud_profile.clone().unwrap_or_default();
                merge_needed = !merge_ops(&base, &local).is_empty();
            }
            Err(e) => cloud_error = Some(format!("{e:#}")),
        }
    }
    Boot {
        prefs,
        account,
        account_error,
        cloud_profile,
        cloud_error,
        migration_error,
        local,
        merge_needed,
    }
}

struct SignInOutcome {
    account: transport::Account,
    cloud_profile: Option<Profile>,
    local: Profile,
    merge_needed: bool,
}

fn sign_in_outcome() -> anyhow::Result<SignInOutcome> {
    let account = transport::login()?;
    let local = Profile::load(&home().join("progress.json")).unwrap_or_default();
    let cloud_profile = store::load(&cloud_dir(), &account.actor)?;
    let base = cloud_profile.clone().unwrap_or_default();
    let merge_needed = !merge_ops(&base, &local).is_empty();
    Ok(SignInOutcome {
        account,
        cloud_profile,
        local,
        merge_needed,
    })
}

fn sync_roundtrip(actor: &str) -> anyhow::Result<Value> {
    let (cursor, ops) = store::pending(&cloud_dir(), actor)?;
    transport::sync(actor, cursor, &ops)
}

fn lab() -> String {
    let fallback = "https://hallpasslabs.com";
    let raw = std::env::var("HP_ORIGIN").unwrap_or_else(|_| fallback.into());
    let mut url = url::Url::parse(&raw)
        .ok()
        .filter(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.username().is_empty()
                && url.password().is_none()
        })
        .unwrap_or_else(|| url::Url::parse(fallback).unwrap());
    url.set_path("/lab");
    url.set_query(None);
    url.set_fragment(None);
    url.to_string()
}

fn cloud_button(
    cx: &Cx,
    label: &'static str,
    symbol: &'static str,
    gold: bool,
    action: CloudAct,
) -> Stateful<Div> {
    let control = interactive(("cloud-action", next_id()), label);
    styled_button(control, label, symbol, gold)
        .on_click(cx.listener(move |s, _, w, cx| s.cloud_action(action, w, cx)))
        .on_key_down(cx.listener(move |s, e: &KeyDownEvent, w, cx| {
            if matches!(e.keystroke.key.as_str(), "enter" | "space")
                && e.keystroke.modifiers == Modifiers::default()
            {
                cx.stop_propagation();
                w.prevent_default();
                if !e.is_held {
                    s.cloud_action(action, w, cx)
                }
            }
        }))
}

impl Hall {
    pub(super) fn bootstrap_cloud(&mut self, w: &Window, cx: &mut Cx) {
        if self.cloud.booting || cloud_bypass() {
            self.cloud.bootstrapped = true;
            return;
        }
        self.cloud.booting = true;
        cx.spawn_in(w, async move |this, cx| {
            let boot = cx
                .background_executor()
                .spawn(async move { load_boot() })
                .await;
            let Some(this) = this.upgrade() else {
                return;
            };
            this.update_in(cx, |s, w, cx| {
                s.cloud.booting = false;
                s.cloud.bootstrapped = true;
                s.cloud.prefs = boot.prefs.clone();
                s.cloud.local_store_error = boot.migration_error;
                if let Some(error) = boot.account_error {
                    s.cloud.error = Some(error);
                }
                if let Some(error) = boot.cloud_error {
                    s.cloud.error = Some(format!("Cloud storage is unavailable · {error}"));
                } else if let Some(account) = boot.account {
                    let fresh = boot.cloud_profile.is_none();
                    let decided = s.cloud.prefs.merge_decided.contains(&account.actor);
                    if boot.merge_needed && !decided {
                        s.cloud.merge = Some(MergePrompt {
                            actor: account.actor.clone(),
                            local: boot.local,
                            cloud: boot.cloud_profile.clone(),
                            fresh,
                        });
                    }
                    s.cloud.pending_switch = Some(PendingSwitch::Cloud {
                        actor: account.actor.clone(),
                        profile: boot.cloud_profile.unwrap_or_default(),
                    });
                    s.cloud.account = Some(account);
                    s.cloud.dirty = true;
                }
                s.process_cloud_switch(w, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    // Apply auth changes on completion even if macOS has suspended drawing.
    // Rendering also retries a deferred switch after a failed draft save.
    pub(super) fn process_cloud_switch(&mut self, w: &mut Window, cx: &mut Cx) {
        let Some(switch) = self.cloud.pending_switch.take() else {
            return;
        };
        // A browser sign-in can finish while the editor is still open.
        if (self.draft_save.is_some() || self.save_error) && !self.save() {
            self.cloud.pending_switch = Some(switch);
            self.cloud.error = Some("Could not save your draft before switching profiles.".into());
            return;
        }
        match switch {
            PendingSwitch::Cloud { actor, profile } => self.adopt_cloud(actor, profile, w, cx),
            PendingSwitch::Local { profile, error } => {
                self.read_error = error.is_some();
                if let Some(error) = error {
                    self.msg = format!(
                        "Could not read progress.json. Saving paused to preserve your file. {error}"
                    );
                }
                self.adopt_local(profile, w, cx);
            }
        }
    }

    fn prepare_profile_switch(&mut self) {
        self.cloud.generation += 1;
        self.cloud.syncing = false;
        self.cloud.pending_ops = 0;
        self.cloud.rejected_ops = 0;
        self.cloud.last_attempt = None;
        self.trail.clear();
        self.queue.clear();
        self.reset_workspace();
        if matches!(self.page, Page::Study(_)) {
            self.page = Page::Home;
        }
    }

    fn adopt_cloud(&mut self, actor: String, profile: Profile, w: &mut Window, cx: &mut Cx) {
        self.prepare_profile_switch();
        self.p = profile;
        self.cloud.active_actor = actor;
        self.cloud.saved_profile = Some(self.p.clone());
        self.cloud.dirty = true;
        self.read_error = false;
        self.save_error = false;
        self.name
            .update(cx, |s, cx| s.set_value(self.p.name.clone(), w, cx));
        cx.notify();
    }

    fn adopt_local(&mut self, profile: Profile, w: &mut Window, cx: &mut Cx) {
        self.prepare_profile_switch();
        self.p = profile;
        self.cloud.active_actor = "local".into();
        self.cloud.saved_profile = Some(self.p.clone());
        self.cloud.dirty = false;
        self.cloud.pending_ops = 0;
        self.save_error = false;
        self.name
            .update(cx, |s, cx| s.set_value(self.p.name.clone(), w, cx));
        cx.notify();
    }

    pub(super) fn save_cloud_partition(&mut self) -> bool {
        let actor = self.cloud.active_actor.clone();
        let base = self.cloud.saved_profile.clone().unwrap_or_default();
        let ops = if same_profile(&base, &self.p) {
            Vec::new()
        } else {
            bridge::diff(&base, &self.p)
        };
        match store::save(&cloud_dir(), &actor, &self.p, &ops) {
            Ok(()) => {
                if self.save_error && self.msg.starts_with("Progress could not be saved") {
                    self.msg.clear();
                }
                self.save_error = false;
                self.cloud.saved_profile = Some(self.p.clone());
                self.cloud.dirty = true;
                self.cloud.pending_ops += ops.len();
                self.cloud.error = None;
                true
            }
            Err(e) => {
                self.save_error = true;
                self.msg = format!("Progress could not be saved • {e:#}");
                false
            }
        }
    }

    pub(super) fn mirror_local_save(&mut self) {
        match store::save(&cloud_dir(), "local", &self.p, &[]) {
            Ok(()) => {
                self.cloud.saved_profile = Some(self.p.clone());
                self.cloud.local_store_error = None;
            }
            Err(e) => self.cloud.local_store_error = Some(format!("{e:#}")),
        }
    }

    pub(super) fn cloud_tick(&mut self, cx: &mut Cx) {
        if !self.cloud.bootstrapped || offline() || self.cloud.signing_in || self.cloud.signing_out
        {
            return;
        }
        if self.cloud.merge.is_some() || !self.cloud.signed_in_here() {
            return;
        }
        let due = self
            .cloud
            .last_attempt
            .is_none_or(|last| last.elapsed() >= Duration::from_secs(SYNC_SECONDS));
        if !self.cloud.syncing && (due || (self.cloud.dirty && self.cloud.error.is_none())) {
            self.cloud_sync(cx);
        }
    }

    pub(super) fn cloud_sync(&mut self, cx: &mut Cx) {
        if self.cloud.signing_out || self.cloud.signing_in || self.cloud.pending_switch.is_some() {
            return;
        }
        if offline() {
            self.cloud.error = Some("Offline mode is on. Cloud sync is paused.".into());
            return;
        }
        let Some(account) = self.cloud.account.clone() else {
            self.cloud.error = Some("Sign in before syncing.".into());
            return;
        };
        if account.actor != self.cloud.active_actor {
            self.cloud.error =
                Some("Choose whether to merge local progress before syncing.".into());
            return;
        }
        if account.expires_at != 0 && account.expires_at <= now_ms() {
            self.cloud.error = Some("Your sign-in expired. Sign in again.".into());
            return;
        }
        if self.cloud.syncing {
            return;
        }
        if self.save_error {
            cx.notify();
        }
        if !self.save() {
            self.cloud.error = Some("Fix local cloud storage before syncing.".into());
            cx.notify();
            return;
        }

        self.cloud.syncing = true;
        self.cloud.dirty = false;
        self.cloud.error = None;
        self.cloud.last_attempt = Some(Instant::now());
        self.cloud.generation += 1;
        let generation = self.cloud.generation;
        let actor = account.actor.clone();
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move { sync_roundtrip(&actor) })
                .await;
            this.update(cx, |s, cx| {
                s.finish_cloud_sync(generation, outcome, cx);
            })
            .ok();
        })
        .detach();
    }

    fn finish_cloud_sync(&mut self, generation: u64, outcome: anyhow::Result<Value>, cx: &mut Cx) {
        if generation != self.cloud.generation {
            return;
        }
        if self.page == Page::Profile || self.cloud_needs_overlay() || self.save_error {
            cx.notify();
        }
        self.cloud.syncing = false;
        let actor = self.cloud.active_actor.clone();
        match outcome {
            Err(e) => {
                self.cloud.error = Some(format!("Sync failed · {e:#}"));
                self.cloud.dirty = true;
            }
            Ok(reply) => {
                // A reply can beat the draft autosave timer. Persist any new
                // edits before advancing the saved snapshot or the cursor.
                if self
                    .cloud
                    .saved_profile
                    .as_ref()
                    .is_none_or(|p| !same_profile(p, &self.p))
                    && !self.save()
                {
                    self.cloud.dirty = true;
                    cx.notify();
                    return;
                }
                let changes = match store::replayable_changes(&cloud_dir(), &actor, &reply) {
                    Ok(changes) => changes,
                    Err(e) => {
                        self.cloud.error = Some(format!("Cannot read pending edits · {e:#}"));
                        self.cloud.dirty = true;
                        return;
                    }
                };
                let mut profile = self.p.clone();
                if let Err(e) = bridge::apply(&mut profile, &changes) {
                    self.cloud.error = Some(format!(
                        "Server changes could not be replayed safely · {e:#}"
                    ));
                    self.cloud.dirty = true;
                    return;
                }
                if let Err(e) = store::commit(&cloud_dir(), &actor, &profile, &reply) {
                    self.cloud.error = Some(format!("Sync reply could not be committed · {e:#}"));
                    self.cloud.dirty = true;
                    return;
                }
                // Compare only populated batches. Acknowledging our own writes
                // or receiving an empty poll should not invalidate the full window.
                let changed = !changes.is_empty() && !same_profile(&self.p, &profile);
                self.p = profile;
                if changed {
                    cx.notify();
                    cx.emit(ProfileSynced);
                }
                self.cloud.saved_profile = Some(self.p.clone());
                self.cloud.rejected_ops += reply
                    .get("rejected")
                    .and_then(Value::as_array)
                    .map_or(0, |rows| rows.len());
                let remaining = match store::pending(&cloud_dir(), &actor) {
                    Ok((_, ops)) => ops.len(),
                    Err(error) => {
                        self.cloud.error =
                            Some(format!("Could not check remaining edits · {error:#}"));
                        self.cloud.dirty = true;
                        return;
                    }
                };
                self.cloud.pending_ops = remaining;
                let more = reply.get("more").and_then(Value::as_bool).unwrap_or(false);
                if more || remaining > 0 {
                    self.cloud.dirty = true;
                }
                if self.cloud.dirty {
                    self.cloud_sync(cx);
                }
            }
        }
    }

    fn complete_setup(&mut self) {
        self.cloud.prefs.seen_setup = true;
        if let Err(e) = self.cloud.prefs.save() {
            self.cloud.error = Some(format!("Cloud preference could not be saved · {e:#}"));
        }
    }

    fn cloud_action(&mut self, action: CloudAct, w: &mut Window, cx: &mut Cx) {
        match action {
            CloudAct::SignIn => self.cloud_sign_in(w, cx),
            CloudAct::StayLocal => {
                self.complete_setup();
                self.cloud.error = None;
                self.msg =
                    "Staying local · progress remains in progress.json on this device.".into();
            }
            CloudAct::SignOut => self.cloud_sign_out(w, cx),
            CloudAct::SyncNow => self.cloud_sync(cx),
            CloudAct::OpenLab => cx.open_url(&lab()),
            CloudAct::Merge => self.cloud_merge(w, cx),
            CloudAct::KeepSeparate => self.cloud_keep_separate(),
        }
        cx.notify();
    }

    fn cloud_sign_in(&mut self, w: &Window, cx: &mut Cx) {
        if offline() {
            self.cloud.error = Some("Offline mode is on. Turn it off before signing in.".into());
            return;
        }
        if self.cloud.booting
            || self.cloud.signing_in
            || self.cloud.signing_out
            || self.cloud.account.is_some()
        {
            return;
        }
        self.complete_setup();
        self.cloud.signing_in = true;
        self.cloud.error = None;
        cx.spawn_in(w, async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move { sign_in_outcome() })
                .await;
            let Some(this) = this.upgrade() else {
                return;
            };
            this.update_in(cx, |s, w, cx| {
                s.cloud.signing_in = false;
                match outcome {
                    Err(e) => {
                        s.cloud.error = Some(format!("Sign-in did not finish · {e:#}"));
                    }
                    Ok(outcome) => {
                        let fresh = outcome.cloud_profile.is_none();
                        let decided = s.cloud.prefs.merge_decided.contains(&outcome.account.actor);
                        if outcome.merge_needed && !decided {
                            s.cloud.merge = Some(MergePrompt {
                                actor: outcome.account.actor.clone(),
                                local: outcome.local,
                                cloud: outcome.cloud_profile.clone(),
                                fresh,
                            });
                        }
                        s.cloud.pending_switch = Some(PendingSwitch::Cloud {
                            actor: outcome.account.actor.clone(),
                            profile: outcome.cloud_profile.unwrap_or_default(),
                        });
                        s.cloud.account = Some(outcome.account);
                        s.cloud.error = None;
                        s.cloud.dirty = true;
                    }
                }
                s.process_cloud_switch(w, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn cloud_sign_out(&mut self, w: &Window, cx: &mut Cx) {
        if self.cloud.signing_out {
            return;
        }
        if self.cloud.using_cloud() && !self.save() {
            self.cloud.error = Some("Save your changes before signing out.".into());
            return;
        }
        self.cloud.generation += 1;
        self.cloud.syncing = false;
        self.cloud.signing_out = true;
        self.cloud.error = None;
        cx.spawn_in(w, async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    // Revocation may fail after this device has cleared its
                    // Keychain item. Always leave the account in that case.
                    let logout = transport::logout().map_err(|e| format!("{e:#}"));
                    let signed_out = logout.is_ok() || matches!(transport::current(), Ok(None));
                    let local =
                        Profile::load(&home().join("progress.json")).map_err(|e| format!("{e:#}"));
                    (logout, signed_out, local)
                })
                .await;
            let Some(this) = this.upgrade() else {
                return;
            };
            this.update_in(cx, |s, w, cx| {
                s.cloud.signing_out = false;
                let (logout, signed_out, local) = outcome;
                s.cloud.error = logout.err();
                if signed_out {
                    s.cloud.account = None;
                    s.cloud.merge = None;
                    s.cloud.syncing = false;
                    s.cloud.generation += 1;
                    match local {
                        Ok(profile) => {
                            s.cloud.pending_switch = Some(PendingSwitch::Local {
                                profile,
                                error: None,
                            });
                        }
                        Err(error) => {
                            s.cloud.pending_switch = Some(PendingSwitch::Local {
                                profile: Profile::default(),
                                error: Some(error),
                            });
                        }
                    }
                }
                s.process_cloud_switch(w, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn cloud_merge(&mut self, w: &mut Window, cx: &mut Cx) {
        if self.cloud.pending_switch.is_some() {
            return;
        }
        let Some(prompt) = self.cloud.merge.clone() else {
            return;
        };
        let base = if self.cloud.active_actor == prompt.actor {
            self.p.clone()
        } else {
            prompt.cloud.clone().unwrap_or_default()
        };
        let merged = merge_profiles(&base, &prompt.local);
        let ops = bridge::diff(&base, &merged);
        match store::save(&cloud_dir(), &prompt.actor, &merged, &ops) {
            Ok(()) => {
                self.cloud.merge = None;
                self.cloud.prefs.merge_decided.insert(prompt.actor.clone());
                self.adopt_cloud(prompt.actor, merged, w, cx);
                self.cloud.error = self
                    .cloud
                    .prefs
                    .save()
                    .err()
                    .map(|e| format!("Could not save merge choice · {e:#}"));
                self.msg = "Device progress merged into this cloud account. progress.json was left unchanged.".into();
            }
            Err(e) => {
                self.cloud.error = Some(format!("Merge could not be saved locally · {e:#}"));
            }
        }
    }

    fn cloud_keep_separate(&mut self) {
        let Some(prompt) = self.cloud.merge.take() else {
            return;
        };
        self.cloud.prefs.merge_decided.insert(prompt.actor.clone());
        if let Err(e) = self.cloud.prefs.save() {
            self.cloud.error = Some(format!("Cloud preference could not be saved · {e:#}"));
        }
        self.msg =
            "Cloud and device progress are separate. progress.json was left unchanged.".into();
    }

    pub(super) fn cloud_setup_panel(&self, cx: &Cx) -> Div {
        let width = (viewport().inner() - 2. * viewport().gutter()).min(560.);
        card()
            .w(px(width))
            .max_w_full()
            .p(px(look().space(space::XL)))
            .gap(px(look().space(space::MD)))
            .bg(material::fill(Level::Floating))
            .border_1()
            .border_color(rgb(colors().strong_edge))
            .shadow(vec![material::shade(12., 38., -4., 185)])
            .child(
                row()
                    .gap(px(space::SM))
                    .child(icon("cloud", mark::LARGE, colors().accent))
                    .child(
                        col()
                            .gap(px(space::TINY))
                            .child(title("Choose where your progress lives", ty::SECTION))
                            .child(txt(
                                "Hall Pass works fully offline. Cloud sync is optional and uses a separate account partition.",
                                ty::CONTROL,
                                colors().soft,
                            )),
                    ),
            )
            .child(txt(
                "Sign in to synchronize passes, drafts and study preferences. Or stay local; nothing is uploaded and progress.json remains the device copy.",
                ty::BODY,
                colors().ink,
            ))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .child(cloud_button(cx, "Sign in securely", "log-in", true, CloudAct::SignIn))
                    .child(cloud_button(cx, "Stay local", "check", false, CloudAct::StayLocal))
                    .child(cloud_button(cx, "Open lab", "external-link", false, CloudAct::OpenLab)),
            )
            .child(
                txt(self.cloud.status(), ty::META, colors().soft).id("cloud-sync-state").role(Role::Status),
            )
    }

    pub(super) fn cloud_merge_panel(&self, cx: &Cx) -> Div {
        let Some(prompt) = &self.cloud.merge else {
            return div();
        };
        let width = (viewport().inner() - 2. * viewport().gutter()).min(560.);
        let title_text = if prompt.fresh {
            "Import this device’s progress?"
        } else {
            "Merge this device’s progress?"
        };
        card()
            .w(px(width))
            .max_w_full()
            .p(px(look().space(space::XL)))
            .gap(px(look().space(space::MD)))
            .bg(material::fill(Level::Floating))
            .border_1()
            .border_color(rgb(colors().strong_edge))
            .shadow(vec![material::shade(12., 38., -4., 185)])
            .child(title(title_text, ty::SECTION))
            .child(txt(
                format!(
                    "This device has {} and {}. Merge adds missing cloud-syncable work to the signed-in account. If both copies have the same draft, the cloud copy wins; the original progress.json is not changed or deleted.",
                    count(prompt.local.completed.len(), "passed exercise", "passed exercises"),
                    count(prompt.local.drafts.len(), "saved draft", "saved drafts"),
                ),
                ty::BODY,
                colors().ink,
            ))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .child(cloud_button(cx, "Merge device progress", "upload", true, CloudAct::Merge))
                    .child(cloud_button(cx, "Keep separate", "x", false, CloudAct::KeepSeparate)),
            )
            .child(txt(self.cloud.status(), ty::META, colors().soft).id("account-sync-state").role(Role::Status))
    }

    pub(super) fn cloud_overlay(&self, cx: &Cx) -> Div {
        let panel = if self.cloud.merge.is_some() {
            self.cloud_merge_panel(cx)
        } else {
            self.cloud_setup_panel(cx)
        };
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .child(div().absolute().inset_0().bg(rgba(if look().modern() {
                DARK_SCRIM
            } else {
                SCRIM
            })))
            .child(panel.relative().occlude().tab_group())
    }

    pub(super) fn cloud_controls(&self, cx: &Cx) -> Div {
        let signed_in = self.cloud.account.is_some();
        let active = self.cloud.signed_in_here();
        let mut detail = if let Some(account) = &self.cloud.account {
            format!(
                "{} · {} · account {}",
                account.name,
                account.email,
                account.actor.chars().take(10).collect::<String>()
            )
        } else {
            "Optional sync for passes, drafts, study goal and text size.".into()
        };
        if active {
            detail.push_str(" · this account partition is active");
        } else if signed_in {
            detail.push_str(" · local partition is active");
        }
        let mut controls = row().flex_wrap().gap(px(space::XS));
        if signed_in {
            controls = controls
                .child(cloud_button(
                    cx,
                    "Sync now",
                    "refresh-cw",
                    true,
                    CloudAct::SyncNow,
                ))
                .child(cloud_button(
                    cx,
                    "Sign out",
                    "log-out",
                    false,
                    CloudAct::SignOut,
                ));
        } else {
            controls = controls.child(cloud_button(
                cx,
                if self.cloud.signing_in {
                    "Signing in…"
                } else {
                    "Sign in"
                },
                "log-in",
                true,
                CloudAct::SignIn,
            ));
        }
        controls = controls.child(cloud_button(
            cx,
            "Open lab",
            "external-link",
            false,
            CloudAct::OpenLab,
        ));
        let mut status = self.cloud.status();
        if let Some(error) = &self.cloud.local_store_error {
            status.push_str(&format!(" Local mirror unavailable · {error}"));
        }
        card()
            .p(px(look().space(space::MD)))
            .child(
                col()
                    .gap(px(space::SM))
                    .child(title("Hall Pass Cloud", ty::CARD_TITLE))
                    .child(txt(detail, ty::CONTROL, colors().soft))
                    .child(txt(
                        "Sync stores cloud progress in a separate per-account partition. Notes, portfolios and custom module data remain local to this device; progress.json is preserved as the local partition’s backup.",
                        ty::CONTROL,
                        colors().soft,
                    ))
                    .child(controls)
                    .child(txt(status, ty::META, colors().accent).id("welcome-sync-state").role(Role::Status)),
            )
    }

    pub(super) fn cloud_needs_overlay(&self) -> bool {
        self.cloud.merge.is_some() || self.cloud.setup_visible()
    }
}

#[cfg(feature = "visual-tests")]
fn session_locked() -> bool {
    // Only the opt-in, interactive Mac smoke run reads the session flag.
    let state = std::process::Command::new("/usr/sbin/ioreg")
        .args(["-n", "Root", "-d1"])
        .output()
        .expect("read Mac session state");
    assert!(state.status.success());
    let flags = String::from_utf8_lossy(&state.stdout);
    assert!(flags.contains("kCGSSessionOnConsoleKey"));
    flags.contains("CGSSessionScreenIsLocked\"=Yes")
}

#[cfg(feature = "visual-tests")]
async fn wait_for_visibility(cx: &mut AsyncWindowContext, visible: bool, manual: bool) {
    let deadline = Instant::now() + Duration::from_secs(if manual { 600 } else { 15 });
    while cx.update(|w, _| w.is_visible()).unwrap() != visible
        || (manual && session_locked() == visible)
    {
        assert!(
            Instant::now() < deadline,
            "window visibility never reached {visible}"
        );
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
    }
}

/// Exercise the real commit and cached Achievements view without a network,
/// input events, focus changes, or forcing a visible window to redraw.
#[cfg(feature = "visual-tests")]
pub(super) async fn check_refresh(this: WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    use serde_json::json;
    let reveal = std::env::var("HALL_PASS_SMOKE").as_deref() == Ok("cloud-reveal");
    let manual = reveal && std::env::var_os("HALL_PASS_WAIT_FOR_UNLOCK").is_some();
    let actor = "a".repeat(64);
    cx.update(|w, cx| {
        this.update(cx, |v, cx| {
            v.p.reduce_motion = true;
            v.cloud.active_actor = actor.clone();
            v.cloud.saved_profile = Some(v.p.clone());
            store::save(&cloud_dir(), &actor, &v.p, &[]).unwrap();
            v.go(Page::Awards, w, cx);
            cx.notify();
        })
        .unwrap()
    })
    .unwrap();
    for expected in [0, 10] {
        let rendered = || {
            smoke::SCHOLAR_COUNT.get().is_some_and(|(count, visible)| {
                count == expected && (!reveal || expected == 0 || visible)
            })
        };
        for _ in 0..100 {
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
            if rendered() {
                break;
            }
        }
        if !reveal && !rendered() {
            // An occluded window has no display link. Verify that Stage queued
            // the refresh before sampling the offscreen contents separately.
            cx.update(|w, cx| {
                assert!(
                    !w.is_visible(),
                    "visible window failed to refresh to {expected}"
                );
                if expected != 0 {
                    assert!(smoke::DEFERRED_REFRESH.get());
                }
                println!("occluded window, sampling offscreen frame at {expected}");
                w.draw(cx).clear(cx);
            })
            .unwrap();
        }
        assert!(
            rendered(),
            "Scholar {expected} missing, last frame {:?}",
            smoke::SCHOLAR_COUNT.get()
        );
        if expected == 0 {
            if reveal {
                wait_for_visibility(cx, true, manual).await;
                println!("Scholar 0 visible, waiting for window to be hidden");
                if !manual {
                    cx.update(|_, cx| cx.hide()).unwrap();
                }
                wait_for_visibility(cx, false, manual).await;
            }
            this.update(cx, |v, cx| {
                let m: Module =
                    serde_json::from_str(include_str!("../../modules/8-org.hallpass.general.json"))
                        .unwrap();
                let mut remote = v.p.clone();
                for step in m.path().into_iter().take(10) {
                    remote.submit(&m, step, true, today());
                }
                let changes = bridge::diff(&v.p, &remote);
                let mut reply =
                    json!({"acked":[],"rejected":[],"changes":changes,"cursor":10,"more":false});
                // Replaying the same batch and polling again should not produce extra refreshes.
                for _ in 0..2 {
                    v.finish_cloud_sync(v.cloud.generation, Ok(reply.clone()), cx);
                    assert!(v.cloud.error.is_none(), "{:?}", v.cloud.error);
                }
                reply["changes"] = json!([]);
                v.finish_cloud_sync(v.cloud.generation, Ok(reply), cx);
                assert!(v.cloud.error.is_none(), "{:?}", v.cloud.error);
                assert!(v.celebration.is_none());
            })
            .unwrap();
            if reveal {
                assert!(smoke::DEFERRED_REFRESH.get());
                println!("Scholar 10 committed while hidden, waiting for visibility");
                if !manual {
                    cx.update(|_, cx| cx.activate(true)).unwrap();
                }
                wait_for_visibility(cx, true, manual).await;
            }
        }
    }
    println!("Scholar 10 rendered, one sync event");
    assert_eq!(smoke::SYNC_REFRESH.get(), 1);
    std::fs::write(home().join("complete"), "cloud").unwrap();
    cx.update(|_, cx| cx.quit()).unwrap();
}

#[cfg(test)]
mod tests {
    use super::{Profile, merge_profiles, same_profile};

    #[test]
    fn merge_unions_progress_and_keeps_cloud_conflict_winner() {
        let first = "module/exercise/first";
        let second = "module/exercise/second";
        let day = chrono::NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        let mut cloud = Profile::default();
        cloud.completed.insert(first.into(), day);
        cloud.drafts.insert(first.into(), "cloud".into());
        let mut local = Profile::default();
        local.completed.insert(second.into(), day);
        local.drafts.insert(first.into(), "local".into());
        local.drafts.insert(second.into(), "local only".into());
        let merged = merge_profiles(&cloud, &local);
        assert!(merged.completed.contains_key(first));
        assert!(merged.completed.contains_key(second));
        assert_eq!(merged.drafts.get(first).map(String::as_str), Some("cloud"));
        assert_eq!(
            merged.drafts.get(second).map(String::as_str),
            Some("local only")
        );
    }

    #[test]
    fn empty_cloud_imports_local_profile_exactly() {
        let local = Profile {
            name: "Learner".into(),
            large: true,
            ..Default::default()
        };
        let merged = merge_profiles(&Profile::default(), &local);
        assert!(same_profile(&merged, &local));
    }
}
