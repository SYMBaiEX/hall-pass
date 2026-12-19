use super::*;
use hall_pass::cloud::{bridge, store, transport};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const NATIVE_SYNC: bool = cfg!(any(target_os = "macos", target_os = "ios"));
const SYNC_SECONDS: u64 = 15;
const STATUS_ACTIONS_INLINE: f32 = 900.;
const COMPACT_CLOUD_WIDTH: f32 = 720.;
const COMPACT_CLOUD_HEIGHT: f32 = 560.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SyncTrigger {
    Automatic,
    Manual,
}

pub(super) struct ProfileSynced;
impl EventEmitter<ProfileSynced> for Hall {}
#[derive(Clone, Debug, PartialEq, Eq)]
enum CloudAct {
    SignIn,
    Resume(String),
    CancelSignIn,
    ConfirmSignOut,
    StaySignedIn,
    StayLocal,
    SignOut,
    SyncNow,
    OpenLab,
    Billing,
    Help,
    ToggleDetails,
    Export,
    Review(usize),
    Copy(String, bool),
    Resolve(String, bool),
    RemoveLocal,
    ConfirmRemoval,
    Merge,
    KeepSeparate,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct CloudPrefs {
    seen_setup: bool,
    merge_decided: BTreeSet<String>,
    // Hints only. No names, email, credentials or authority to open a profile.
    methods: BTreeMap<String, transport::Provider>,
    // A restart must not cause a paused account to hammer the gateway.
    retry_at_ms: BTreeMap<String, u64>,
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
        fresh: bool,
    },
    Local {
        profile: Profile,
        error: Option<String>,
    },
}

#[derive(Clone, Debug)]
pub(super) struct CloudUi {
    pub(super) open_draft: bridge::OpenDraft,
    bootstrapped: bool,
    booting: bool,
    pub(super) account: Option<transport::Account>,
    pub(super) active_actor: String,
    saved_profile: Profile,
    pending_switch: Option<PendingSwitch>,
    merge: Option<MergePrompt>,
    prefs: CloudPrefs,
    login: Option<transport::LoginAttempt>,
    needs_sign_in: bool,
    confirming_sign_out: bool,
    pending_accounts: BTreeMap<String, usize>,
    retry: Option<CloudAct>,
    review_index: usize,
    remove_local: bool,
    confirmed_removal: Option<(String, Box<Profile>)>,
    signing_out: bool,
    syncing: bool,
    dirty: bool,
    generation: u64,
    pending_ops: usize,
    rejected_ops: usize,
    error: Option<String>,
    local_store_error: Option<String>,
    last_attempt: Option<Instant>,
    sync_hold: Option<transport::SyncHold>,
    details_open: bool,
}

#[derive(Clone, Debug)]
struct StatusCopy {
    headline: String,
    guidance: String,
    technical: Option<String>,
}

impl StatusCopy {
    fn new(headline: impl Into<String>, guidance: impl Into<String>) -> Self {
        Self {
            headline: headline.into(),
            guidance: guidance.into(),
            technical: None,
        }
    }

    fn spoken(&self) -> String {
        if self.guidance.is_empty() {
            self.headline.clone()
        } else {
            format!("{}. {}", self.headline.trim_end_matches('.'), self.guidance)
        }
    }
}

impl CloudUi {
    pub(super) fn new(profile: &Profile) -> Self {
        Self {
            open_draft: Default::default(),
            bootstrapped: false,
            booting: false,
            account: None,
            active_actor: "local".into(),
            saved_profile: profile.clone(),
            pending_switch: None,
            merge: None,
            prefs: CloudPrefs::default(),
            login: None,
            needs_sign_in: false,
            confirming_sign_out: false,
            pending_accounts: BTreeMap::new(),
            retry: None,
            review_index: 0,
            remove_local: false,
            confirmed_removal: None,
            signing_out: false,
            syncing: false,
            dirty: false,
            generation: 0,
            pending_ops: 0,
            rejected_ops: 0,
            error: None,
            local_store_error: None,
            last_attempt: None,
            sync_hold: None,
            details_open: false,
        }
    }
    // A newly adopted partition and a failed attempt both start dirty.
    fn needs_snapshot(&self, profile: &Profile, save_error: bool) -> bool {
        self.dirty || save_error || self.saved_profile != *profile
    }

    fn automatic_sync_due(&self, now: Instant, save_error: bool) -> bool {
        let due = self.last_attempt.is_none_or(|last| {
            now.saturating_duration_since(last) >= Duration::from_secs(SYNC_SECONDS)
        });
        !self.syncing && (due || (!save_error && self.dirty && self.error.is_none()))
    }

    fn allow_sync_attempt(&mut self, trigger: SyncTrigger, now: u64, message: &mut String) -> bool {
        if self.syncing || self.paused(now) {
            return false;
        }
        if trigger == SyncTrigger::Manual {
            self.sync_hold = None;
            profile::clear_export_notice(message);
        }
        self.sync_hold.is_none()
    }

    fn local_save_failed(
        &mut self,
        now: Instant,
        message: &mut String,
        error: impl std::fmt::Display,
    ) {
        // A failed preflight never reaches the network attempt timestamp.
        // Preserve any current export result or other foreground warning.
        self.last_attempt = Some(now);
        if message.is_empty() || message.starts_with("Progress could not be saved") {
            *message = format!("Progress could not be saved • {error:#}");
        }
    }

    fn setup_visible(&self) -> bool {
        // On a phone or tablet, start in local study and offer sign-in
        // from Profile. A possible merge always needs an explicit choice.
        !cfg!(target_os = "ios")
            && self.bootstrapped
            && !self.prefs.seen_setup
            && self.account.is_none()
            && !cloud_bypass()
    }
    pub(super) fn using_cloud(&self) -> bool {
        self.active_actor != "local"
    }
    fn signed_in_here(&self) -> bool {
        self.account
            .as_ref()
            .is_some_and(|account| account.actor == self.active_actor)
    }
    fn can_remove_local(&self, profile: &Profile) -> bool {
        self.signed_in_here()
            && !self.syncing
            && self.pending_ops == 0
            && self.rejected_ops == 0
            && profile.draft_conflicts.is_empty()
    }

    fn confirm_removal(&mut self) {
        self.confirmed_removal = self.remove_local.then(|| {
            (
                self.active_actor.clone(),
                Box::new(self.saved_profile.clone()),
            )
        });
    }

    // Logout and a deferred profile switch can both outlast the confirmation.
    // Notes and other local-only changes need protection even with an empty queue.
    fn take_removal(&mut self, current: &Profile) -> bool {
        let confirmed = self.confirmed_removal.take();
        if !self.remove_local {
            return false;
        }
        let unchanged = confirmed.is_some_and(|(actor, profile)| {
            actor == self.active_actor
                && *profile == self.saved_profile
                && current == &self.saved_profile
                && self.pending_ops == 0
                && self.rejected_ops == 0
        });
        if !unchanged {
            self.error = Some("Signed out. Local copy kept because your work changed.".into());
        }
        unchanged
    }

    fn sign_in_failed(&mut self, error: anyhow::Error, retry: CloudAct) {
        self.retry = Some(retry);
        self.error = Some(format!("{error:#}"));
    }

    fn paused(&self, now: u64) -> bool {
        self.prefs
            .retry_at_ms
            .get(&self.active_actor)
            .is_some_and(|until| (1..=3_600_000).contains(&until.saturating_sub(now)))
    }

    fn sync_failed(&mut self, error: anyhow::Error) {
        self.needs_sign_in = error.is::<transport::SignInRequired>();
        self.dirty = true;
        self.error = None;
        match error.downcast_ref::<transport::SyncHold>() {
            Some(transport::SyncHold::RetryAfter(seconds)) => {
                self.prefs.retry_at_ms.insert(
                    self.active_actor.clone(),
                    now_ms().saturating_add(seconds * 1000),
                );
            }
            Some(hold) => self.sync_hold = Some(*hold),
            None if !self.needs_sign_in => self.error = Some(format!("Sync failed · {error:#}")),
            None => {}
        }
    }

    fn identity(&self) -> String {
        self.account
            .as_ref()
            .map(|account| format!("{} · {}", account.provider.label(), account.email))
            .unwrap_or_else(|| "Local profile".into())
    }

    fn remember(&mut self, mut account: transport::Account) {
        let previous = self.prefs.methods.get(&account.actor).copied();
        if account.provider == transport::Provider::Unknown {
            account.provider = previous.unwrap_or_default();
        }
        if previous != Some(account.provider) {
            self.prefs
                .methods
                .insert(account.actor.clone(), account.provider);
            if let Err(error) = self.prefs.save() {
                self.error = Some(format!("Could not save the sign-in method · {error:#}"));
            }
        }
        self.needs_sign_in = false;
        self.account = Some(account);
    }

    fn accept_account(&mut self, account: transport::Account, cloud_profile: Option<Profile>) {
        let actor = account.actor.clone();
        self.remember(account);
        self.dirty = true;
        self.last_attempt = None;
        // Reauthentication must not replace a live draft with an older snapshot.
        if actor == self.active_actor {
            return;
        }
        self.pending_switch = Some(PendingSwitch::Cloud {
            actor,
            fresh: cloud_profile.is_none(),
            profile: cloud_profile.unwrap_or_default(),
        });
    }

    // Only offer an import once the editor has finished composing and saved.
    // An earlier prompt would hide the editor and snapshot an older local draft.
    fn take_saved_switch(&mut self, current: &Profile) -> Option<PendingSwitch> {
        let switch = self.pending_switch.take()?;
        if let PendingSwitch::Cloud {
            actor,
            profile,
            fresh,
        } = &switch
            && !self.using_cloud()
            && !self.prefs.merge_decided.contains(actor)
            && needs_merge(profile, current)
        {
            self.merge = Some(MergePrompt {
                actor: actor.clone(),
                local: current.clone(),
                cloud: Some(profile.clone()),
                fresh: *fresh,
            });
        }
        Some(switch)
    }

    fn status(&self, unsaved: bool) -> String {
        if unsaved || !NATIVE_SYNC || offline() {
            self.status_copy(unsaved).spoken()
        } else {
            self.online_status()
        }
    }

    fn status_copy(&self, unsaved: bool) -> StatusCopy {
        let mut copy = if unsaved {
            StatusCopy::new(
                "Changes not saved",
                "Keep Hall Pass open until you save or export your work.",
            )
        } else if !NATIVE_SYNC {
            StatusCopy::new(
                "Your progress stays on this device",
                "Cloud sync is available in the Mac, iPhone and iPad apps and the web workspace.",
            )
        } else if offline() {
            StatusCopy::new(
                "You’re working offline",
                "Cloud sign-in and sync are paused. To use Cloud again, reopen Hall Pass without offline mode.",
            )
        } else {
            self.online_status_copy()
        };
        copy.technical = self.technical_detail();
        copy
    }

    fn online_status(&self) -> String {
        self.online_status_copy().spoken()
    }

    fn online_status_copy(&self) -> StatusCopy {
        if self.retry.is_some() {
            return StatusCopy::new(
                "Sign-in didn’t finish",
                "Choose Retry sign-in to open a fresh browser link.",
            );
        }
        if self.error.is_some() {
            let guidance = if self.signed_in_here() {
                "Your latest changes are saved on this device. Choose Sync now to try again."
            } else if self.account.is_none() {
                "Your latest changes are saved on this device. Sign in when you’re ready to try again."
            } else {
                "Your latest changes are saved on this device. Choose Help if this keeps happening."
            };
            return StatusCopy::new("Cloud sync needs attention", guidance);
        }
        if self.login.is_some() {
            return StatusCopy::new(
                "Finish signing in",
                "Continue in your browser. If the window closed, cancel here and try again.",
            );
        }
        if self.signing_out {
            return StatusCopy::new("Signing out", "Keep Hall Pass open while this finishes.");
        }
        if self.needs_sign_in {
            return StatusCopy::new(
                "Sign in again to sync",
                "Your changes are saved on this device and will be sent after you sign in.",
            );
        }
        if self.syncing {
            return StatusCopy::new(
                "Syncing progress",
                "You can keep studying while Hall Pass saves your work.",
            );
        }
        let Some(account) = &self.account else {
            return StatusCopy::new(
                "Your progress stays on this device",
                "Sign in when you want cloud backup or access on another device.",
            );
        };
        if account.actor != self.active_actor {
            return StatusCopy::new(
                "Choose how to combine progress",
                "Merge this device’s work into the signed-in account, or keep the two copies separate.",
            );
        }
        if self.paused(now_ms()) {
            return StatusCopy::new(
                "Sync is paused",
                "Changes stay on this device and will retry automatically.",
            );
        }
        if self.sync_hold == Some(transport::SyncHold::SubscriptionRequired) {
            return StatusCopy::new(
                "Cloud sync needs a plan",
                if cfg!(target_os = "ios") {
                    "Your account doesn’t include sync. You can keep studying on this device."
                } else {
                    "Choose Cloud plan to review options. Your changes stay on this device."
                },
            );
        }
        if self.sync_hold == Some(transport::SyncHold::UpdateRequired) {
            return StatusCopy::new(
                "Update Hall Pass to sync",
                "Install the latest version. Your changes stay on this device until then.",
            );
        }
        if self.sync_hold.is_some() {
            return StatusCopy::new(
                "Sync is paused",
                "Your changes stay on this device. Follow the action below to continue.",
            );
        }
        let conflicts = self.saved_profile.draft_conflicts.len();
        if conflicts > 0 {
            return StatusCopy::new(
                format!(
                    "Review {}",
                    count(conflicts, "draft conflict", "draft conflicts")
                ),
                "Choose which version to keep below before sync can finish.",
            );
        }
        if self.rejected_ops > 0 {
            return StatusCopy::new(
                "Some changes weren’t accepted",
                "Export a copy before contacting support.",
            );
        }
        if self.dirty || self.pending_ops > 0 {
            return StatusCopy::new(
                format!(
                    "{} waiting to sync",
                    count(self.pending_ops.max(1), "change", "changes")
                ),
                "Hall Pass will send them automatically.",
            );
        }
        StatusCopy::new(
            "Progress is synced",
            format!("Hall Pass Cloud is keeping a copy for {}.", account.name),
        )
    }

    fn technical_detail(&self) -> Option<String> {
        let mut details = Vec::new();
        if NATIVE_SYNC && offline() {
            details.push(
                "Offline mode was enabled at launch with HALL_PASS_OFFLINE. Relaunch without that setting to resume cloud sign-in and sync. Drafts, notes, portfolios and custom module data stay on this device; progress.json is the local backup."
                    .to_owned(),
            );
        }
        if let Some(error) = &self.error {
            details.push(error.clone());
        }
        if self.needs_sign_in {
            details.push(
                "The saved cloud session expired or was rejected. Unsent edits remain queued on this device."
                    .to_owned(),
            );
        }
        if self.paused(now_ms()) {
            details.push(
                "The server asked Hall Pass to wait before the next sync attempt. The retry time is stored locally so restarting the app does not reset it."
                    .to_owned(),
            );
        }
        if let Some(hold) = self.sync_hold {
            details.push(hold.to_string());
        }
        if let Some(error) = &self.local_store_error {
            details.push(format!("Local mirror unavailable · {error}"));
        }
        if details.is_empty() {
            None
        } else {
            Some(details.join(" "))
        }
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
    !NATIVE_SYNC
        || offline()
        || std::env::var_os("HALL_PASS_ENGINE_SMOKE").is_some()
        || home().join(".test-profile").is_file()
        || std::env::var_os("HALL_PASS_SMOKE").is_some()
}

fn merge_profiles(cloud: &Profile, local: &Profile) -> Profile {
    if cloud == &Profile::default() {
        let mut merged = local.clone();
        bridge::reconcile_certificates(&mut merged);
        return merged;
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
        if merged
            .drafts
            .get(key)
            .is_some_and(|existing| existing != value)
        {
            bridge::preserve_device_draft(&mut merged, key, value);
        } else {
            merged.drafts.insert(key.clone(), value.clone());
        }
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
    bridge::reconcile_certificates(&mut merged);
    merged
}

fn needs_merge(cloud: &Profile, local: &Profile) -> bool {
    let merged = merge_profiles(cloud, local);
    merged.draft_conflicts != cloud.draft_conflicts || !bridge::diff(cloud, &merged).is_empty()
}

fn import_local_store(local: &Profile) -> anyhow::Result<()> {
    let dir = cloud_dir();
    let stored = store::load(&dir, "local")?;
    if stored.as_ref() == Some(local) {
        return Ok(());
    }
    store::save(&dir, "local", local, &[])
}

struct Boot {
    prefs: CloudPrefs,
    pending_accounts: BTreeMap<String, usize>,
    account: Option<transport::Account>,
    account_error: Option<String>,
    cloud_profile: Option<Profile>,
    cloud_error: Option<String>,
    migration_error: Option<String>,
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
    let pending_accounts = store::pending_accounts(&cloud_dir()).unwrap_or_else(|e| {
        cloud_error = Some(format!("Could not read saved work · {e:#}"));
        BTreeMap::new()
    });
    if let Some(account) = &account {
        match store::load(&cloud_dir(), &account.actor) {
            Ok(profile) => {
                cloud_profile = profile;
            }
            Err(e) => cloud_error = Some(format!("{e:#}")),
        }
    }
    Boot {
        prefs,
        pending_accounts,
        account,
        account_error,
        cloud_profile,
        cloud_error,
        migration_error,
    }
}

struct SignInOutcome {
    account: transport::Account,
    cloud_profile: Option<Profile>,
}

fn sign_in_outcome(
    attempt: &transport::LoginAttempt,
    expected: Option<(String, transport::Provider)>,
    active: &str,
) -> anyhow::Result<SignInOutcome> {
    let account = transport::login_for(
        attempt,
        expected
            .as_ref()
            .map(|(actor, method)| (actor.as_str(), *method)),
    )?;
    if account.actor == active {
        // Keep the live editor. A browser login may span many autosaves.
        return Ok(SignInOutcome {
            account,
            cloud_profile: None,
        });
    }
    let cloud_profile = store::load(&cloud_dir(), &account.actor).inspect_err(|_| {
        // Do not keep a newly installed credential if its partition cannot load.
        let _ = transport::logout();
    })?;
    Ok(SignInOutcome {
        account,
        cloud_profile,
    })
}

struct SyncPoll {
    reply: Value,
    idle: bool,
    method: Option<transport::Provider>,
}

impl SyncPoll {
    fn new(cursor: u64, sent: usize, reply: Value) -> Self {
        // A cursor can advance without visible changes (e.g. expired reviews).
        let idle = sent == 0
            && reply["cursor"].as_u64() == Some(cursor)
            && reply["more"] == false
            && ["changes", "acked", "rejected"]
                .iter()
                .all(|key| reply[*key].as_array().is_some_and(Vec::is_empty));
        Self {
            reply,
            idle,
            method: None,
        }
    }
}

fn sync_roundtrip(actor: &str) -> anyhow::Result<SyncPoll> {
    let (cursor, ops) = store::pending(&cloud_dir(), actor)?;
    let reply = transport::sync(actor, cursor, &ops)?;
    let mut poll = SyncPoll::new(cursor, ops.len(), reply);
    poll.method = Some(serde_json::from_value(poll.reply["provider"].clone())?);
    Ok(poll)
}

fn cloud_page(path: &str) -> String {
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
    url.set_path(path);
    url.set_query(None);
    url.set_fragment(None);
    url.to_string()
}

fn cloud_action_events(cx: &Cx, control: Stateful<Div>, action: CloudAct) -> Stateful<Div> {
    let click = action.clone();
    control
        .on_click(cx.listener(move |s, _, w, cx| s.cloud_action(click.clone(), w, cx)))
        .on_key_down(cx.listener(move |s, e: &KeyDownEvent, w, cx| {
            if matches!(e.keystroke.key.as_str(), "enter" | "space")
                && e.keystroke.modifiers == Modifiers::default()
            {
                cx.stop_propagation();
                w.prevent_default();
                if !e.is_held {
                    s.cloud_action(action.clone(), w, cx)
                }
            }
        }))
}

fn cloud_button(
    cx: &Cx,
    label: &str,
    symbol: &'static str,
    gold: bool,
    action: CloudAct,
) -> Stateful<Div> {
    let control = interactive(("cloud-action", next_id()), label.to_owned());
    cloud_action_events(cx, styled_button(control, label, symbol, gold), action)
}

fn cloud_link(cx: &Cx, label: &str, symbol: &'static str, action: CloudAct) -> Stateful<Div> {
    let control = interactive(("cloud-action", next_id()), label.to_owned());
    let link = control
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(space::XXS))
        .h(px(layout::ACTION - 8.))
        .px(px(space::SM))
        .rounded(px(look().corner(radius::CHIP)))
        .when(pills(), |v| v.rounded_full())
        .border_1()
        .border_color(rgb(colors().control_edge))
        .cursor_pointer()
        .hover(|v| {
            v.bg(material::fill(Level::Well))
                .border_color(rgb(colors().selected_edge))
        })
        .focus_visible(|v| v.border_color(rgb(colors().accent)))
        .child(icon(symbol, mark::SMALL, colors().soft))
        .child(
            txt(label, ty::META, colors().soft).font_weight(if look().modern() {
                FontWeight::MEDIUM
            } else {
                FontWeight::BOLD
            }),
        );
    cloud_action_events(cx, link, action)
}

fn cloud_detail_panel(detail: &str, compact: bool) -> Div {
    div()
        .flex_none()
        .p(px(if compact { space::XS } else { space::SM }))
        .rounded(px(look().corner(radius::CHIP)))
        .border_1()
        .border_color(rgb(colors().control_edge))
        .bg(material::fill(Level::Well))
        .child(txt(
            detail.to_owned(),
            if compact { ty::META } else { ty::CONTROL },
            colors().soft,
        ))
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
                s.cloud.prefs = boot.prefs;
                s.cloud.pending_accounts = boot.pending_accounts;
                for actor in s.cloud.pending_accounts.keys() {
                    s.cloud.prefs.methods.entry(actor.clone()).or_default();
                }
                s.cloud.local_store_error = boot.migration_error;
                if let Some(error) = boot.account_error {
                    s.cloud.error = Some(error);
                }
                if let Some(error) = boot.cloud_error {
                    s.cloud.error = Some(format!("Cloud storage is unavailable · {error}"));
                } else if let Some(account) = boot.account {
                    s.cloud.accept_account(account, boot.cloud_profile);
                }
                s.process_cloud_switch(w, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn study_input_composing(&self, cx: &Cx) -> bool {
        let Page::Study(id) = &self.page else {
            return false;
        };
        if self.notes.read(cx).is_composing() {
            return true;
        }
        // Other editor entities may still belong to a previous lesson.
        let Some((_, _, _, lesson)) = self.lib.lookup(id) else {
            return false;
        };
        if lesson.exercise.portfolio() {
            self.writing.read(cx).is_composing()
        } else if lesson.exercise.code() {
            self.editor.read(cx).is_composing()
        } else {
            self.entry.read(cx).is_composing()
        }
    }

    // Apply auth changes on completion even if macOS has suspended drawing.
    // Render retries after the IME commits or cancels, or a failed save recovers.
    pub(super) fn process_cloud_switch(&mut self, w: &mut Window, cx: &mut Cx) {
        // Marked text has not emitted Change yet. Keep subscriptions alive.
        if self.cloud.pending_switch.is_none() || self.study_input_composing(cx) {
            return;
        }
        if (self.draft_save.is_some() || self.save_error) && !self.save() {
            self.cloud.error = Some("Could not save your draft before switching profiles.".into());
            return;
        }
        let Some(switch) = self.cloud.take_saved_switch(&self.p) else {
            return;
        };
        match switch {
            PendingSwitch::Cloud { actor, profile, .. } => self.adopt_cloud(actor, profile, w, cx),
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
        self.cloud.review_index = 0;
        self.cloud.retry = None;
        self.cloud.details_open = false;
        self.cloud.remove_local = false;
        self.cloud.last_attempt = None;
        self.cloud.sync_hold = None;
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
        self.cloud.pending_ops = self
            .cloud
            .pending_accounts
            .get(&actor)
            .copied()
            .unwrap_or_default();
        match store::rejected_count(&cloud_dir(), &actor) {
            Ok(n) => self.cloud.rejected_ops = n,
            Err(error) => {
                self.cloud.error = Some(format!("Cannot check rejected edits · {error:#}"))
            }
        }
        self.cloud.active_actor = actor;
        self.cloud.saved_profile = self.p.clone();
        self.cloud.dirty = true;
        self.read_error = false;
        self.save_error = false;
        self.name
            .update(cx, |s, cx| s.set_value(self.p.name.clone(), w, cx));
        cx.notify();
    }

    fn adopt_local(&mut self, profile: Profile, w: &mut Window, cx: &mut Cx) {
        // The final save, including edits made while sign-out was pending,
        // has already updated this actor's count. Boot reloads all counts.
        let actor = self.cloud.active_actor.clone();
        if self.cloud.pending_ops == 0 {
            self.cloud.pending_accounts.remove(&actor);
        } else {
            self.cloud
                .pending_accounts
                .insert(actor.clone(), self.cloud.pending_ops);
        }
        if self.cloud.take_removal(&self.p) {
            match store::clear_account(&cloud_dir(), &actor) {
                Ok(()) => {
                    self.cloud.prefs.methods.remove(&actor);
                    self.cloud.prefs.retry_at_ms.remove(&actor);
                    self.cloud.prefs.merge_decided.remove(&actor);
                    if let Err(error) = self.cloud.prefs.save() {
                        self.cloud.error =
                            Some(format!("Could not remove saved sign-in hint · {error:#}"));
                    }
                }
                Err(error) => {
                    self.cloud.error = Some(format!("Signed out. Local copy kept · {error:#}"))
                }
            }
        }
        self.prepare_profile_switch();
        self.p = profile;
        self.cloud.active_actor = "local".into();
        self.cloud.saved_profile = self.p.clone();
        self.cloud.dirty = false;
        self.cloud.pending_ops = 0;
        self.save_error = false;
        self.name
            .update(cx, |s, cx| s.set_value(self.p.name.clone(), w, cx));
        cx.notify();
    }

    pub(super) fn save_cloud_partition(&mut self) -> bool {
        // Background sync also flushes the draft, without dismissing the
        // foreground export result as an explicit save or Retry would.
        self.draft_save = None;
        let actor = self.cloud.active_actor.clone();
        let base = &self.cloud.saved_profile;
        let ops = if base == &self.p {
            Vec::new()
        } else {
            bridge::diff(base, &self.p)
        };
        match store::save(&cloud_dir(), &actor, &self.p, &ops) {
            Ok(()) => {
                if self.save_error && self.msg.starts_with("Progress could not be saved") {
                    self.msg.clear();
                }
                self.save_error = false;
                self.cloud.saved_profile = self.p.clone();
                self.cloud.dirty = true;
                self.cloud.pending_ops += ops.len();
                self.cloud.error = None;
                true
            }
            Err(e) => {
                self.save_error = true;
                self.cloud
                    .local_save_failed(Instant::now(), &mut self.msg, e);
                false
            }
        }
    }

    pub(super) fn mirror_local_save(&mut self) {
        match store::save(&cloud_dir(), "local", &self.p, &[]) {
            Ok(()) => {
                self.cloud.saved_profile = self.p.clone();
                self.cloud.local_store_error = None;
            }
            Err(e) => self.cloud.local_store_error = Some(format!("{e:#}")),
        }
    }

    pub(super) fn cloud_tick(&mut self, cx: &mut Cx) {
        if !self.cloud.bootstrapped
            || offline()
            || self.cloud.login.is_some()
            || self.cloud.signing_out
            || self.cloud.needs_sign_in
        {
            return;
        }
        if self.cloud.merge.is_some() || !self.cloud.signed_in_here() {
            return;
        }
        if self
            .cloud
            .automatic_sync_due(Instant::now(), self.save_error)
        {
            self.cloud_sync(cx, SyncTrigger::Automatic);
        }
    }

    fn cloud_sync(&mut self, cx: &mut Cx, trigger: SyncTrigger) {
        if self.cloud.signing_out
            || self.cloud.login.is_some()
            || self.cloud.needs_sign_in
            || self.cloud.pending_switch.is_some()
        {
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
            self.cloud.needs_sign_in = true;
            self.cloud.error = None;
            cx.notify();
            return;
        }
        if !self
            .cloud
            .allow_sync_attempt(trigger, now_ms(), &mut self.msg)
        {
            return;
        }
        if self.save_error {
            cx.notify();
        }
        if self.cloud.needs_snapshot(&self.p, self.save_error) && !self.save_cloud_partition() {
            self.cloud
                .error
                .get_or_insert_with(|| "Fix local cloud storage before syncing.".into());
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

    fn finish_cloud_sync(
        &mut self,
        generation: u64,
        outcome: anyhow::Result<SyncPoll>,
        cx: &mut Cx,
    ) {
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
                self.cloud.sync_failed(e);
                if self.cloud.paused(now_ms())
                    && let Err(error) = self.cloud.prefs.save()
                {
                    self.cloud.error =
                        Some(format!("Could not save the sync retry time · {error:#}"));
                }
            }
            Ok(SyncPoll {
                reply,
                idle,
                method,
            }) => {
                if let (Some(provider), Some(mut account)) = (method, self.cloud.account.clone()) {
                    account.provider = provider;
                    self.cloud.remember(account);
                }
                // A reply can beat the draft autosave timer. Persist any new
                // edits before advancing the saved snapshot or the cursor.
                if (self.save_error || self.cloud.saved_profile != self.p)
                    && !self.save_cloud_partition()
                {
                    self.cloud.dirty = true;
                    cx.notify();
                    return;
                }
                // An edit saved during transport still needs the normal queue drain.
                if idle && !self.cloud.dirty {
                    self.cloud.pending_ops = 0;
                    return;
                }
                let profile = match store::replay_profile(&cloud_dir(), &actor, &self.p, &reply) {
                    Ok(profile) => profile,
                    Err(e) => {
                        self.cloud.error = Some(format!(
                            "Server changes could not be replayed safely · {e:#}"
                        ));
                        self.cloud.dirty = true;
                        return;
                    }
                };
                if let Err(e) = store::commit(&cloud_dir(), &actor, &profile, &reply) {
                    self.cloud.error = Some(format!("Sync reply could not be committed · {e:#}"));
                    self.cloud.dirty = true;
                    return;
                }
                // Compare only populated batches. Acknowledging our own writes
                // or receiving an empty poll should not invalidate the full window.
                if let Page::Study(id) = &self.page
                    && let Some((module, _, _, lesson)) = self.lib.lookup(id)
                    && self
                        .cloud
                        .open_draft
                        .observe(&module.credit(lesson), &self.p, &profile)
                {
                    self.msg = "Cloud draft changed. Reopen the lesson to see it, or keep editing a separate copy.".into();
                }
                let changed = self.p != profile;
                self.p = profile;
                if changed {
                    cx.notify();
                    cx.emit(ProfileSynced);
                }
                self.cloud.saved_profile = self.p.clone();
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
                    self.cloud_sync(cx, SyncTrigger::Automatic);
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
            CloudAct::SignIn => self.cloud_sign_in(None, w, cx),
            CloudAct::Resume(actor) => self.cloud_sign_in(Some(actor), w, cx),
            CloudAct::CancelSignIn => {
                if self
                    .cloud
                    .login
                    .as_ref()
                    .is_some_and(|attempt| attempt.cancel())
                {
                    self.cloud.login = None;
                    self.cloud.error = None;
                    self.msg = "Sign-in cancelled. Your saved work remains on this device.".into();
                }
            }
            CloudAct::ConfirmSignOut => self.cloud_sign_out(w, cx),
            CloudAct::StaySignedIn => {
                self.cloud.confirming_sign_out = false;
                self.cloud.remove_local = false;
            }
            CloudAct::RemoveLocal => self.cloud.remove_local = true,
            CloudAct::ConfirmRemoval => {
                if self.cloud.remove_local && self.cloud.signed_in_here() {
                    self.cloud_sign_out(w, cx);
                }
            }
            CloudAct::Help => cx.open_url("https://hallpasslabs.com/help"),
            CloudAct::ToggleDetails => self.cloud.details_open = !self.cloud.details_open,
            CloudAct::Export => {
                if self.cloud.signed_in_here() {
                    match store::export_account(&cloud_dir(), &self.cloud.active_actor, &self.p) {
                        Ok(doc) => self.save_document(doc, "Hall-Pass-progress.json", "json", cx),
                        Err(e) => self.msg = format!("{} {e:#}", profile::EXPORT_FAILED),
                    }
                }
            }
            CloudAct::Review(index) => self.cloud.review_index = index,
            CloudAct::Copy(id, alternative) => {
                if let Some(copy) = self.p.draft_conflicts.get(&id) {
                    let text = if alternative {
                        copy.text.clone()
                    } else {
                        self.p.drafts.get(&copy.credit).cloned().unwrap_or_default()
                    };
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                    self.msg = "Draft copied.".into();
                }
            }
            CloudAct::Resolve(id, restore) => self.resolve_draft(&id, restore, cx),
            CloudAct::StayLocal => {
                self.complete_setup();
                self.cloud.error = None;
                self.msg =
                    "Staying local · progress remains in progress.json on this device.".into();
            }
            CloudAct::SignOut => {
                self.cloud.remove_local = false;
                self.cloud.confirming_sign_out =
                    !self.cloud.signing_out && self.cloud.account.is_some();
            }
            CloudAct::SyncNow => self.cloud_sync(cx, SyncTrigger::Manual),
            CloudAct::OpenLab => cx.open_url(&cloud_page("/lab")),
            CloudAct::Billing => cx.open_url(&cloud_page("/billing")),
            CloudAct::Merge => self.cloud_merge(w, cx),
            CloudAct::KeepSeparate => self.cloud_keep_separate(),
        }
        cx.notify();
    }

    fn resolve_draft(&mut self, id: &str, restore: bool, cx: &mut Cx) {
        if !self.cloud.signed_in_here()
            || self.cloud.signing_out
            || self.cloud.syncing
            || !self.save()
        {
            return;
        }
        let result = bridge::resolve_draft(&self.p, id, restore).and_then(|(next, edits)| {
            store::save(&cloud_dir(), &self.cloud.active_actor, &next, &edits)?;
            Ok((next, edits.len()))
        });
        match result {
            Ok((next, queued)) => {
                self.p = next;
                self.cloud.saved_profile = self.p.clone();
                self.cloud.pending_ops += queued;
                self.cloud.dirty = true;
                self.cloud.error = None;
                self.msg = "Draft choice saved on this device.".into();
                self.cloud_sync(cx, SyncTrigger::Automatic);
            }
            Err(e) => self.cloud.error = Some(format!("Both versions kept · {e:#}")),
        }
    }

    fn cloud_sign_in(&mut self, resume: Option<String>, w: &Window, cx: &mut Cx) {
        if offline() {
            self.cloud.error = Some("Offline mode is on. Turn it off before signing in.".into());
            return;
        }
        if self.cloud.booting
            || self.cloud.login.is_some()
            || self.cloud.signing_out
            || self.cloud.pending_switch.is_some()
            || (self.cloud.account.is_some()
                && !(self.cloud.needs_sign_in
                    && resume.as_deref() == Some(self.cloud.active_actor.as_str())))
        {
            return;
        }
        self.complete_setup();
        if self.cloud.retry.is_some() && self.msg.starts_with("Sign-in didn’t finish") {
            self.msg.clear();
        }
        let attempt = transport::LoginAttempt::default();
        let active = self.cloud.active_actor.clone();
        self.cloud.retry = None;
        let retry = resume.clone().map_or(CloudAct::SignIn, CloudAct::Resume);
        let expected = resume.map(|actor| {
            let provider = self
                .cloud
                .prefs
                .methods
                .get(&actor)
                .copied()
                .unwrap_or_default();
            (actor, provider)
        });
        self.cloud.login = Some(attempt.clone());
        self.cloud.confirming_sign_out = false;
        self.cloud.error = None;
        cx.spawn_in(w, async move |this, cx| {
            let pending = attempt.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move { sign_in_outcome(&pending, expected, &active) })
                .await;
            let Some(this) = this.upgrade() else {
                return;
            };
            this.update_in(cx, |s, w, cx| {
                if !s
                    .cloud
                    .login
                    .as_ref()
                    .is_some_and(|current| current.same_attempt(&attempt))
                {
                    return;
                }
                s.cloud.login = None;
                match outcome {
                    Err(e) => {
                        s.cloud.sign_in_failed(e, retry);
                        if s.page != Page::Profile {
                            s.msg = "Sign-in didn’t finish. Open Profile and choose Retry sign-in."
                                .into();
                        }
                    }
                    Ok(outcome) => {
                        s.cloud.error = None;
                        s.cloud
                            .accept_account(outcome.account, outcome.cloud_profile);
                        if s.cloud.signed_in_here() {
                            s.cloud_sync(cx, SyncTrigger::Automatic);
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

    fn cloud_sign_out(&mut self, w: &Window, cx: &mut Cx) {
        if !self.cloud.confirming_sign_out
            || self.cloud.signing_out
            || self.cloud.login.is_some()
            || self.cloud.pending_switch.is_some()
        {
            return;
        }
        if self.cloud.using_cloud() && !self.save() {
            self.cloud.error = Some("Save your changes before signing out.".into());
            return;
        }
        // The final save can queue a draft after the erase prompt was opened.
        if self.cloud.remove_local && !self.cloud.can_remove_local(&self.p) {
            self.cloud.remove_local = false;
            self.cloud.error = Some("Local copy kept. Resolve or sync your changes first.".into());
            cx.notify();
            return;
        }
        self.cloud.generation += 1;
        self.cloud.syncing = false;
        self.cloud.confirm_removal();
        self.cloud.signing_out = true;
        self.cloud.confirming_sign_out = false;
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
                s.cloud.confirming_sign_out = false;
                let (logout, signed_out, local) = outcome;
                s.cloud.error = logout.err();
                if !signed_out {
                    s.cloud.confirmed_removal = None;
                }
                if signed_out {
                    s.cloud.account = None;
                    s.cloud.needs_sign_in = false;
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
                let queued = self.cloud.pending_ops + ops.len();
                self.adopt_cloud(prompt.actor, merged, w, cx);
                self.cloud.pending_ops = queued;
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
                            .flex_1()
                            .min_w_0()
                            .gap(px(space::TINY))
                            .child(title("Where to save your progress", ty::SECTION))
                            .child(txt(
                                "You can study offline either way.",
                                ty::CONTROL,
                                colors().soft,
                            )),
                    ),
            )
            .child(txt(
                "Sign in to sync your progress, drafts and study preferences. Choose Stay local to keep them on this device only.",
                ty::BODY,
                colors().ink,
            ))
            .child(txt(
                "Anyone using your Mac login can read saved work, even after you sign out of Hall Pass. Use a private macOS account and turn on FileVault.",
                ty::CONTROL,
                colors().soft,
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
                txt(self.cloud.status(self.saving_paused()), ty::META, colors().soft).id("cloud-sync-state").role(Role::Status).aria_label(self.cloud.status(self.saving_paused())),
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
            .child(txt(self.cloud.identity(), ty::CONTROL, colors().accent))
            .child(txt(
                format!(
                    "This device has {} and {}. Merge adds missing cloud-syncable work to the signed-in account. If drafts differ, keep the cloud draft and review the device copy in Profile. Your original progress.json stays on this device.",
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
            .child(txt(self.cloud.status(self.saving_paused()), ty::META, colors().soft).id("account-sync-state").role(Role::Status).aria_label(self.cloud.status(self.saving_paused())))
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
            .child(
                panel
                    .relative()
                    .occlude()
                    .tab_group()
                    .id("cloud-decision")
                    .role(Role::Dialog)
                    .map(|panel| {
                        if cfg!(target_os = "ios") {
                            ScrollRegion {
                                element: panel.max_h_full(),
                                role: Role::Dialog,
                            }
                            .into_any_element()
                        } else {
                            panel.into_any_element()
                        }
                    }),
            )
    }

    pub(super) fn cloud_controls(&self, cx: &Cx) -> Div {
        let signed_in = self.cloud.account.is_some();
        let mut detail = if signed_in {
            self.cloud.identity()
        } else if !NATIVE_SYNC {
            "Use a practice file to share drafts, bookmarks and notes.".into()
        } else if offline() {
            "Backup and sync across devices".into()
        } else if cfg!(target_os = "ios") {
            "Signing in can sync your progress, preferences and draft text, including code. Each sign-in method has a separate profile.".into()
        } else {
            "Sign in to resume a saved account or use another method for a separate profile.".into()
        };
        if signed_in && !self.cloud.signed_in_here() {
            detail.push_str(" · Local profile still active");
        }
        let mut notice: Option<(String, u32)> = None;
        let unsaved = self.saving_paused();
        let compact_offline = !unsaved
            && offline()
            && !signed_in
            && self.cloud.local_store_error.is_none()
            && (viewport().inner() < COMPACT_CLOUD_WIDTH
                || viewport().height < COMPACT_CLOUD_HEIGHT);
        let status_copy = self.cloud.status_copy(unsaved);
        let mut controls = row()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap(px(space::XS));
        if !self.cloud.signing_out {
            if self.cloud.login.is_some() {
                controls = controls.child(cloud_button(
                    cx,
                    "Cancel sign-in",
                    "x",
                    false,
                    CloudAct::CancelSignIn,
                ));
            } else if self.cloud.confirming_sign_out && self.cloud.remove_local {
                notice = Some(("Remove this account’s local copy? This erases saved drafts, notes, portfolios and other work for this account on this device. Cloud progress, other accounts and your Stay local profile remain. Export a copy first.".into(), colors().red));
                controls = controls
                    .child(cloud_button(
                        cx,
                        "Cancel",
                        "x",
                        true,
                        CloudAct::StaySignedIn,
                    ))
                    .child(cloud_button(
                        cx,
                        "Sign out and erase local copy",
                        "trash-2",
                        false,
                        CloudAct::ConfirmRemoval,
                    ));
            } else if self.cloud.confirming_sign_out {
                notice = Some((
                    format!(
                        "Sign out? {} unsent, {} rejected, {} draft conflicts. Anyone with access to this device can read saved work after sign-out. Return to this account to sync pending edits.",
                        self.cloud.pending_ops,
                        self.cloud.rejected_ops,
                        self.p.draft_conflicts.len()
                    ),
                    colors().accent,
                ));
                if self.cloud.can_remove_local(&self.p) {
                    controls = controls.child(cloud_button(
                        cx,
                        "Remove local copy…",
                        "trash-2",
                        false,
                        CloudAct::RemoveLocal,
                    ));
                }
                controls = controls
                    .child(cloud_button(
                        cx,
                        "Stay signed in",
                        "check",
                        true,
                        CloudAct::StaySignedIn,
                    ))
                    .child(cloud_button(
                        cx,
                        "Confirm sign out",
                        "log-out",
                        false,
                        CloudAct::ConfirmSignOut,
                    ));
            } else if signed_in {
                if let Some(retry) = &self.cloud.retry {
                    controls = controls.child(cloud_button(
                        cx,
                        "Retry sign-in",
                        "refresh-cw",
                        true,
                        retry.clone(),
                    ));
                } else if self.cloud.needs_sign_in {
                    controls = controls.child(cloud_button(
                        cx,
                        "Sign in again",
                        "log-in",
                        true,
                        CloudAct::Resume(self.cloud.active_actor.clone()),
                    ));
                } else {
                    if !cfg!(target_os = "ios")
                        && self.cloud.sync_hold == Some(transport::SyncHold::SubscriptionRequired)
                        && !offline()
                    {
                        controls = controls.child(cloud_button(
                            cx,
                            "Cloud plan",
                            "external-link",
                            false,
                            CloudAct::Billing,
                        ));
                    }
                    if !offline() {
                        controls = controls.child(cloud_button(
                            cx,
                            "Sync now",
                            "refresh-cw",
                            true,
                            CloudAct::SyncNow,
                        ));
                    }
                }
                controls = controls.child(cloud_button(
                    cx,
                    "Sign out",
                    "log-out",
                    false,
                    CloudAct::SignOut,
                ));
            } else {
                if NATIVE_SYNC && !offline() {
                    if let Some(retry) = &self.cloud.retry {
                        controls = controls.child(cloud_button(
                            cx,
                            "Retry sign-in",
                            "refresh-cw",
                            true,
                            retry.clone(),
                        ));
                    }
                    for (actor, provider) in &self.cloud.prefs.methods {
                        let short = actor.chars().take(8).collect::<String>();
                        let mut label = format!("Resume {} · {short}", provider.label());
                        if let Some(n) = self.cloud.pending_accounts.get(actor) {
                            label
                                .push_str(&format!(" · {} saved here", count(*n, "edit", "edits")));
                        }
                        controls = controls.child(cloud_button(
                            cx,
                            &label,
                            "log-in",
                            false,
                            CloudAct::Resume(actor.clone()),
                        ));
                    }
                    let label = if self.cloud.prefs.methods.is_empty() {
                        "Sign in"
                    } else {
                        "Use another account"
                    };
                    controls = controls.child(cloud_button(
                        cx,
                        label,
                        "log-in",
                        self.cloud.retry.is_none(),
                        CloudAct::SignIn,
                    ));
                }
            }
        }
        if self.cloud.signed_in_here() && !self.cloud.signing_out {
            controls = controls.child(cloud_button(
                cx,
                "Export progress…",
                "download",
                false,
                CloudAct::Export,
            ));
        }
        if offline() {
            controls = controls
                .child(cloud_link(cx, "Help", "external-link", CloudAct::Help))
                .child(cloud_link(
                    cx,
                    "Open lab",
                    "external-link",
                    CloudAct::OpenLab,
                ));
        } else {
            controls = controls.child(cloud_button(
                cx,
                "Help",
                "external-link",
                false,
                CloudAct::Help,
            ));
            controls = controls.child(cloud_button(
                cx,
                "Open lab",
                "external-link",
                false,
                CloudAct::OpenLab,
            ));
        }
        if status_copy.technical.is_some() {
            controls = controls.child(cloud_link(
                cx,
                if self.cloud.details_open {
                    "Hide details"
                } else {
                    "Technical details"
                },
                if self.cloud.details_open {
                    "chevron-down"
                } else {
                    "chevron-right"
                },
                CloudAct::ToggleDetails,
            ));
        }
        let storage_error = unsaved || self.cloud.local_store_error.is_some();
        let (state, state_symbol, state_color) = if storage_error {
            ("Needs attention", "circle-x", colors().red)
        } else if offline() {
            ("Offline", "cloud", colors().soft)
        } else if self.cloud.error.is_some() {
            ("Needs attention", "circle-x", colors().red)
        } else if self.cloud.signing_out {
            ("Signing out", "log-out", colors().accent)
        } else if self.cloud.login.is_some() {
            ("Finish in browser", "external-link", colors().accent)
        } else if self.cloud.needs_sign_in {
            ("Sign-in needed", "log-in", colors().accent)
        } else if self.cloud.syncing {
            ("Syncing", "refresh-cw", colors().accent)
        } else if !signed_in {
            ("Local only", "cloud", colors().soft)
        } else if !self.cloud.signed_in_here() {
            ("Merge pending", "upload", colors().accent)
        } else if self.cloud.paused(now_ms()) || self.cloud.sync_hold.is_some() {
            ("Paused", "x", colors().accent)
        } else if !self.p.draft_conflicts.is_empty() {
            ("Review drafts", "copy", colors().accent)
        } else if self.cloud.rejected_ops > 0 {
            ("Needs attention", "circle-x", colors().red)
        } else if self.cloud.dirty || self.cloud.pending_ops > 0 {
            ("Waiting to sync", "refresh-cw", colors().accent)
        } else {
            ("Synced", "circle-check", colors().green)
        };
        let status_pill = row()
            .flex_none()
            .gap(px(space::XXS))
            .h(px(if compact_offline {
                layout::ACTION - 8.
            } else {
                layout::ACTION
            }))
            .px(px(if compact_offline {
                space::XS
            } else {
                space::SM
            }))
            .rounded(px(look().corner(radius::CHIP)))
            .when(pills(), |v| v.rounded_full())
            .border_1()
            .border_color(rgb(colors().control_edge))
            .bg(material::fill(Level::Well))
            .child(icon(state_symbol, mark::SMALL, state_color))
            .child(
                txt(state, ty::META, state_color).font_weight(if look().modern() {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::BOLD
                }),
            );
        let badge = row()
            .flex_none()
            .size(px(if compact_offline { 34. } else { layout::BADGE }))
            .justify_center()
            .rounded(px(look().corner(radius::CHIP)))
            .when(pills(), |v| v.rounded_full())
            .border_1()
            .border_color(rgb(colors().selected_edge))
            .bg(material::fill(Level::Selected))
            .child(icon(
                "cloud",
                if compact_offline {
                    mark::SMALL
                } else {
                    mark::MEDIUM
                },
                colors().accent,
            ));
        let visible_status = if compact_offline {
            "You’re offline. Progress saves here. Reopen Hall Pass without offline mode to sync."
                .to_owned()
        } else {
            status_copy.spoken()
        };
        let status_headline = txt(
            if compact_offline {
                visible_status.clone()
            } else {
                status_copy.headline.clone()
            },
            if compact_offline {
                ty::CONTROL
            } else {
                ty::BODY
            },
            colors().ink,
        )
        .font_weight(if compact_offline {
            FontWeight::MEDIUM
        } else if look().modern() {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::BOLD
        })
        .id("welcome-sync-state")
        .role(Role::Status)
        .aria_label(visible_status);
        let status_guidance = (!compact_offline)
            .then(|| txt(status_copy.guidance.clone(), ty::CONTROL, colors().soft));
        let technical_panel = if self.cloud.details_open {
            status_copy
                .technical
                .as_deref()
                .map(|detail| cloud_detail_panel(detail, compact_offline))
        } else {
            None
        };
        let notice_text = notice.map(|(message, color)| txt(message, ty::CONTROL, color));
        // Give the title and account description the full card width on phones.
        let header = if viewport().inner() < 480. {
            col()
                .gap(px(space::XS))
                .child(row().justify_between().child(badge).child(status_pill))
                .child(title("Hall Pass Cloud", ty::CARD_TITLE))
                .when(!compact_offline, |header| {
                    header.child(txt(detail, ty::CONTROL, colors().soft))
                })
        } else {
            let gap = if compact_offline {
                space::SM
            } else {
                space::MD
            };
            let heading = if compact_offline {
                title("Hall Pass Cloud", ty::CARD_TITLE)
            } else {
                col()
                    .min_w_0()
                    .gap(px(space::TINY))
                    .child(title("Hall Pass Cloud", ty::CARD_TITLE))
                    .child(txt(detail, ty::CONTROL, colors().soft))
            };
            row()
                .flex_wrap()
                .gap(px(gap))
                .justify_between()
                .child(
                    row()
                        .flex_1()
                        .min_w_0()
                        .gap(px(gap))
                        .child(badge)
                        .child(heading),
                )
                .child(status_pill)
        };
        if compact_offline {
            return card().p(px(look().space(space::MD))).child(
                col()
                    .gap(px(space::XS))
                    .child(header)
                    .child(status_headline)
                    .children(technical_panel)
                    .child(
                        row()
                            .flex_wrap()
                            .items_center()
                            .justify_end()
                            .gap(px(space::XS))
                            .child(controls.flex_none()),
                    ),
            );
        }
        let status_controls =
            if viewport().inner() >= STATUS_ACTIONS_INLINE && notice_text.is_none() {
                row()
                    .items_center()
                    .justify_between()
                    .gap(px(space::MD))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(space::XXS))
                            .child(status_headline)
                            .children(status_guidance)
                            .children(notice_text),
                    )
                    .child(controls.flex_none())
            } else {
                col()
                    .gap(px(space::SM))
                    .child(
                        col()
                            .min_w_0()
                            .gap(px(space::XXS))
                            .child(status_headline)
                            .children(status_guidance)
                            .children(notice_text),
                    )
                    .child(controls)
            };
        let review = self.draft_review(cx);
        card()
            .p(px(look().space(space::MD)))
            .child(
                col()
                    .gap(px(space::SM))
                    .child(header)
                    .child(status_controls)
                    .children(technical_panel)
                    .when(NATIVE_SYNC && !offline(), |panel| {
                        panel.child(txt(
                            "Each account has separate progress. Notes, portfolios and custom module data stay on this device. To back up a signed-in profile, choose Export progress. The local progress.json file only covers the Stay local profile.",
                            ty::META,
                            colors().soft,
                        ))
                    })
                    .when(review.is_some(), |panel| panel.child(rule()))
                    .children(review),
            )
    }

    fn draft_review(&self, cx: &Cx) -> Option<Div> {
        if !self.cloud.signed_in_here() || self.cloud.signing_out || self.cloud.confirming_sign_out
        {
            return None;
        }
        let conflicts = &self.p.draft_conflicts;
        let index = self
            .cloud
            .review_index
            .min(conflicts.len().saturating_sub(1));
        let (id, copy) = conflicts.iter().nth(index)?;
        let current = self.p.drafts.get(&copy.credit).map_or("", String::as_str);
        let reason = if copy.from_device {
            "This device has a different copy of your account draft."
        } else {
            "Two devices edited the same lesson."
        };
        let preview = |text: &str| {
            if text.is_empty() {
                return "(empty draft)".to_owned();
            }
            let mut chars = text.chars();
            let mut excerpt = chars
                .by_ref()
                .take(180)
                .collect::<String>()
                .replace(['\n', '\r'], " ");
            if chars.next().is_some() {
                excerpt.push('…');
            }
            excerpt
        };
        let mut controls = row().flex_wrap().gap(px(space::XS));
        for (label, alternate) in [("Copy current", false), ("Copy alternate", true)] {
            controls = controls.child(cloud_button(
                cx,
                label,
                "copy",
                false,
                CloudAct::Copy(id.clone(), alternate),
            ));
        }
        if self.p.draft_choices.contains_key(id) {
            controls = controls.child(txt(
                "Choice saved · waiting for cloud confirmation.",
                ty::CONTROL,
                colors().soft,
            ));
        } else if !self.cloud.syncing {
            controls = controls
                .child(cloud_button(
                    cx,
                    "Keep current",
                    "check",
                    true,
                    CloudAct::Resolve(id.clone(), false),
                ))
                .child(cloud_button(
                    cx,
                    "Use alternate",
                    "refresh-cw",
                    false,
                    CloudAct::Resolve(id.clone(), true),
                ));
        }
        if index > 0 {
            controls = controls.child(cloud_button(
                cx,
                "Previous draft",
                "chevron-left",
                false,
                CloudAct::Review(index - 1),
            ));
        }
        if index + 1 < conflicts.len() {
            controls = controls.child(cloud_button(
                cx,
                "Next draft",
                "chevron-right",
                false,
                CloudAct::Review(index + 1),
            ));
        }
        Some(
            col()
                .gap(px(space::SM))
                .child(title(
                    format!(
                        "Draft {} of {} · {}",
                        index + 1,
                        conflicts.len(),
                        copy.lesson
                    ),
                    ty::CARD_TITLE,
                ))
                .child(txt(
                    format!("{reason} Copy the full text or export before choosing a version."),
                    ty::CONTROL,
                    colors().soft,
                ))
                .child(txt(
                    format!("Current · {}", preview(current)),
                    ty::BODY,
                    colors().ink,
                ))
                .child(txt(
                    format!("Alternate · {}", preview(&copy.text)),
                    ty::BODY,
                    colors().ink,
                ))
                .child(controls),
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
            v.cloud.saved_profile = v.p.clone();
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
                let m: Module = serde_json::from_str(include_str!(
                    "../../marketplace/packages/org.hallpass.general.json"
                ))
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
                    v.finish_cloud_sync(
                        v.cloud.generation,
                        Ok(SyncPoll::new(0, 0, reply.clone())),
                        cx,
                    );
                    assert!(v.cloud.error.is_none(), "{:?}", v.cloud.error);
                }
                reply["changes"] = json!([]);
                // A second connection sees the data version change if the UI
                // commits again, even if it rewrites an identical snapshot.
                let monitor =
                    rusqlite::Connection::open(cloud_dir().join("cloud.sqlite3")).unwrap();
                let version = || {
                    monitor
                        .pragma_query_value(None, "data_version", |row| row.get::<_, i64>(0))
                        .unwrap()
                };
                let before = version();
                v.finish_cloud_sync(v.cloud.generation, Ok(SyncPoll::new(10, 0, reply)), cx);
                assert_eq!(version(), before, "idle sync wrote to SQLite");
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
    if !reveal {
        check_milestone_replay(this.clone(), cx, actor);
        check_composing_switch(&this, cx);
    }
    std::fs::write(home().join("complete"), "cloud").unwrap();
    cx.update(|_, cx| cx.quit()).unwrap();
}

// Use the existing isolated cloud fixture and the same marked-text API as UIKit.
#[cfg(feature = "visual-tests")]
fn check_composing_switch(this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    use gpui::EntityInputHandler;

    let lesson = "org.hallpass.general/ge01-arithmetic-with-meaning";
    for (actor, committed) in [("c".repeat(64), None), ("d".repeat(64), Some("日本"))] {
        this.update_in(cx, |v, w, cx| {
            v.adopt_cloud(actor.clone(), Profile::default(), w, cx);
            v.go(Page::Study(lesson.into()), w, cx);
            assert_eq!(v.p.active, lesson);
        })
        .unwrap();
        this.update_in(cx, |v, w, cx| {
            v.notes.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(None, "にほん", Some(3..3), w, cx);
            });
            v.cloud.pending_switch = Some(PendingSwitch::Local {
                profile: Profile::default(),
                error: None,
            });
            v.process_cloud_switch(w, cx);
            assert_eq!(v.cloud.active_actor, actor);
            assert!(v.cloud.pending_switch.is_some());
            v.notes.update(cx, |input, cx| match committed {
                Some(text) => input.replace_text_in_range(None, text, w, cx),
                None => input.replace_and_mark_text_in_range(None, "", None, w, cx),
            });
        })
        .unwrap();
        // Deliver Change before retrying, just as the next render would.
        this.update_in(cx, |v, w, cx| {
            v.process_cloud_switch(w, cx);
            assert_eq!(v.cloud.active_actor, "local");
            assert!(!v.p.notes.contains_key(lesson));
        })
        .unwrap();
        let saved = store::load(&cloud_dir(), &actor).unwrap().unwrap();
        assert_eq!(saved.notes.get(lesson).map(String::as_str), committed);
    }
    println!(
        "Profile switch waited for IME cancellation and saved committed notes to the original profile"
    );
}

#[cfg(feature = "visual-tests")]
fn check_milestone_replay(this: WeakEntity<Hall>, cx: &mut AsyncWindowContext, synced: String) {
    let actor = "b".repeat(64);
    let lesson = "org.hallpass.general/ge01-arithmetic-with-meaning";
    for repeat in [false, true] {
        cx.update(|w, cx| {
            this.update(cx, |v, cx| {
                let profile = if repeat {
                    // Switch away with a visible award, then reopen the SQLite partition.
                    let other = store::load(&cloud_dir(), &synced).unwrap().unwrap();
                    v.adopt_cloud(synced.clone(), other, w, cx);
                    assert!(v.celebration.is_none());
                    store::load(&cloud_dir(), &actor).unwrap().unwrap()
                } else {
                    Profile::default()
                };
                v.adopt_cloud(actor.clone(), profile, w, cx);
                assert!(v.celebration.is_none());
                assert_eq!(v.p.xp(), if repeat { 10 } else { 0 });
                v.p.reduce_motion = true;
                v.act(Act::Go(Page::Paths), w, cx);
                v.act(Act::Go(Page::Study(lesson.into())), w, cx);
                v.show_task = true;
                v.act(Act::Input("900".into()), w, cx);
                let report = evaluate(&v.lib.lookup(lesson).unwrap().3.exercise, "900");
                v.finish_check(report, true, "900", cx);
                let (report, submitted, xp) = v.report.as_ref().unwrap();
                assert!(report.pass && *submitted && !v.save_error);
                assert_eq!(*xp, if repeat { 0 } else { 10 });
                assert_eq!(v.p.xp(), 10);
                if repeat {
                    assert!(v.celebration.is_none());
                } else {
                    assert_eq!(v.celebration.as_ref().unwrap().receipt().count(), 3);
                }
            })
            .unwrap();
            w.draw(cx).clear(cx);
            let file = if repeat {
                "repeat-receipt.png"
            } else {
                "first-receipt.png"
            };
            w.render_to_image()
                .unwrap()
                .save(home().join(file))
                .unwrap();
            if !repeat {
                let previous = this
                    .update(cx, |v, cx| {
                        let previous = v.cloud.account.clone();
                        v.cloud.account = Some(transport::Account {
                            actor: actor.clone(),
                            name: "Reader".into(),
                            email: "reader@example.test".into(),
                            provider: transport::Provider::Google,
                            expires_at: u64::MAX,
                        });
                        v.act(Act::Go(Page::Profile), w, cx);
                        previous
                    })
                    .unwrap();
                w.draw(cx).clear(cx);
                w.render_to_image()
                    .unwrap()
                    .save(home().join("cloud-profile.png"))
                    .unwrap();
                this.update(cx, |v, _| {
                    v.cloud.account = previous;
                })
                .unwrap();
            }
        })
        .unwrap();
    }
    println!("Three unlocks on first completion, none after switching and replay");
}

#[cfg(test)]
mod tests {
    use super::{CloudAct, CloudUi, Profile, SyncPoll, bridge, merge_profiles, transport};

    fn identity(actor: &str) -> transport::Account {
        transport::Account {
            actor: actor.into(),
            name: "Reader".into(),
            email: "reader@example.test".into(),
            provider: transport::Provider::Google,
            expires_at: u64::MAX,
        }
    }

    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn local_only_startup_preserves_save_warnings() {
        let mut ui = CloudUi::new(&Profile::default());
        ui.bootstrapped = true;
        assert!(!ui.setup_visible());
        assert!(ui.status(false).contains("stays on this device"));
        assert_eq!(ui.status_copy(true).headline, "Changes not saved");
    }

    #[test]
    fn blocked_manual_sync_preserves_export_feedback_and_hold() {
        use super::{SyncTrigger, profile};
        let mut ui = CloudUi::new(&Profile::default());
        let mut message = profile::FILE_SHARED.to_owned();
        ui.sync_hold = Some(transport::SyncHold::UpdateRequired);
        ui.prefs.retry_at_ms.insert(ui.active_actor.clone(), 2000);
        assert!(!ui.allow_sync_attempt(SyncTrigger::Manual, 1999, &mut message));
        ui.syncing = true;
        assert!(!ui.allow_sync_attempt(SyncTrigger::Manual, 2000, &mut message));
        ui.syncing = false;
        assert!(!ui.allow_sync_attempt(SyncTrigger::Automatic, 2000, &mut message));
        assert_eq!(message, profile::FILE_SHARED);
        assert!(ui.allow_sync_attempt(SyncTrigger::Manual, 2000, &mut message));
        assert!(message.is_empty());
        assert!(ui.sync_hold.is_none());
    }

    #[test]
    fn failed_local_save_limits_only_automatic_retries_and_keeps_notices() {
        use super::{Duration, Instant, SYNC_SECONDS, profile};
        let mut ui = CloudUi::new(&Profile::default());
        ui.dirty = true;
        ui.pending_ops = 2;
        let start = Instant::now();
        let interval = Duration::from_secs(SYNC_SECONDS);
        let mut message = profile::EXPORT_FAILED.to_owned();
        ui.local_save_failed(start, &mut message, "full");
        assert!(!ui.automatic_sync_due(start + Duration::from_secs(2), true));
        assert!(ui.automatic_sync_due(start + interval, true));
        assert_eq!(message, profile::EXPORT_FAILED);
        ui.error = Some("Network unavailable".into());
        ui.local_save_failed(start + interval, &mut message, "full");
        assert!(!ui.automatic_sync_due(start + interval + Duration::from_secs(2), true));
        assert_eq!(ui.error.as_deref(), Some("Network unavailable"));
        assert_eq!(ui.pending_ops, 2);
        assert!(ui.dirty);
        // A successful explicit save can drain new work immediately.
        ui.error = None;
        assert!(ui.automatic_sync_due(start + interval, false));
        let mut message = profile::FILE_SHARED.to_owned();
        ui.local_save_failed(start, &mut message, "full");
        assert_eq!(message, profile::FILE_SHARED);
        profile::clear_export_notice(&mut message);
        ui.local_save_failed(start, &mut message, "full");
        assert!(message.starts_with("Progress could not be saved"));
    }

    #[test]
    fn delayed_reply_retries_from_the_failed_save_of_the_newer_draft() {
        use super::{Duration, Instant, SYNC_SECONDS};
        let mut current = Profile::default();
        let mut ui = CloudUi::new(&current);
        let sent = Instant::now();
        let interval = Duration::from_secs(SYNC_SECONDS);
        ui.last_attempt = Some(sent);
        ui.syncing = true;
        current.drafts.insert("lesson".into(), "newer input".into());
        let reply = sent + interval + Duration::from_secs(2);
        assert!(!ui.automatic_sync_due(reply, false));
        ui.syncing = false;
        assert!(ui.needs_snapshot(&current, false));
        let mut warning = String::from("Keep this draft open.");
        ui.local_save_failed(reply, &mut warning, "disk full");
        ui.dirty = true;
        assert!(!ui.automatic_sync_due(reply + Duration::from_secs(2), true));
        assert!(ui.automatic_sync_due(reply + interval, true));
        assert_eq!(warning, "Keep this draft open.");
        assert!(!ui.saved_profile.drafts.contains_key("lesson"));
        assert_eq!(current.drafts["lesson"], "newer input");
    }

    #[test]
    fn save_failure_overrides_cloud_receipts_until_retry() -> anyhow::Result<()> {
        use hall_pass::cloud::store;
        let home = tempfile::tempdir()?;
        let dir = home.path().join("cloud");
        let mut profile = Profile::default();
        let mut ui = CloudUi::new(&profile);
        ui.active_actor = "a".repeat(64);
        ui.account = Some(identity(&ui.active_actor));
        let module = hall_pass::parse(include_bytes!("../../templates/starter.json"), false)?;
        let lesson = module.ordered().next().unwrap();
        let xp = profile.submit(&module, lesson, true, hall_pass::today());
        assert!(xp > 0);
        let ops = bridge::diff(&ui.saved_profile, &profile);
        std::fs::write(&dir, b"busy")?;
        let failed = store::save(&dir, &ui.active_actor, &profile, &ops).is_err();
        assert!(failed);
        assert_eq!(ui.status_copy(failed).headline, "Changes not saved");
        ui.error = Some("Storage unavailable".into());
        assert!(!ui.status(failed).contains("are saved"));
        std::fs::rename(&dir, home.path().join("unblocked"))?;
        store::save(&dir, &ui.active_actor, &profile, &ops)?;
        let saved = store::load(&dir, &ui.active_actor)?.unwrap();
        assert_eq!(saved.history.len(), 1);
        assert_eq!(saved.xp(), usize::from(xp));
        assert_ne!(ui.status_copy(false).headline, "Changes not saved");
        Ok(())
    }

    #[test]
    fn delayed_removal_keeps_newer_edits_and_only_applies_to_the_confirmed_actor() {
        let profile = Profile::default();
        let mut ui = CloudUi::new(&profile);
        ui.active_actor = "a".repeat(64);
        ui.remove_local = true;
        ui.confirm_removal();

        let mut changed = profile.clone();
        changed
            .notes
            .insert("lesson".into(), "Written during sign-out".into());
        assert!(bridge::diff(&profile, &changed).is_empty());
        let mut later = ui.clone();
        assert!(!later.take_removal(&changed));
        let mut saved = ui.clone();
        saved.saved_profile = changed.clone();
        assert!(!saved.take_removal(&changed));
        assert!(saved.error.unwrap().contains("Local copy kept"));

        let mut queued = ui.clone();
        queued.pending_ops = 1;
        assert!(!queued.take_removal(&profile));
        let mut switched = ui.clone();
        switched.active_actor = "b".repeat(64);
        assert!(!switched.take_removal(&profile));
        assert!(ui.take_removal(&profile));
        assert!(!ui.take_removal(&profile));
    }

    #[test]
    fn local_removal_requires_the_current_saved_profile_and_an_empty_queue() {
        let profile = Profile::default();
        let mut ui = CloudUi::new(&profile);
        ui.active_actor = "a".repeat(64);
        ui.account = Some(identity(&ui.active_actor));
        assert!(ui.can_remove_local(&profile));
        ui.pending_ops = 1;
        assert!(!ui.can_remove_local(&profile));
        ui.pending_ops = 0;
        ui.rejected_ops = 1;
        assert!(!ui.can_remove_local(&profile));
        ui.rejected_ops = 0;
        ui.syncing = true;
        assert!(!ui.can_remove_local(&profile));
        ui.syncing = false;
        ui.account = Some(identity(&"b".repeat(64)));
        assert!(!ui.can_remove_local(&profile));
    }

    #[test]
    fn paused_sync_survives_restart_and_does_not_follow_another_actor() {
        let mut ui = CloudUi::new(&Profile::default());
        ui.active_actor = "a".repeat(64);
        ui.account = Some(identity(&ui.active_actor));
        ui.pending_ops = 2;
        ui.sync_failed(transport::SyncHold::RetryAfter(60).into());
        let deadline = ui.prefs.retry_at_ms[&ui.active_actor];
        assert!(ui.paused(super::now_ms()));
        assert!(ui.online_status().contains("automatically"));
        let encoded = serde_json::to_vec(&ui.prefs).unwrap();
        let mut reopened = CloudUi::new(&ui.saved_profile);
        reopened.prefs = serde_json::from_slice(&encoded).unwrap();
        reopened.active_actor = "b".repeat(64);
        assert!(!reopened.paused(deadline - 1));
        reopened.active_actor = ui.active_actor.clone();
        assert!(reopened.paused(deadline - 1));
        assert!(!reopened.paused(deadline));
        assert!(!reopened.paused(deadline - 3_600_001));
        assert_eq!(ui.pending_ops, 2);
        assert!(ui.dirty && !ui.needs_sign_in);
    }

    #[test]
    fn unpaid_sync_keeps_the_session_and_unsent_work() {
        let mut ui = CloudUi::new(&Profile::default());
        ui.active_actor = "a".repeat(64);
        ui.account = Some(identity(&ui.active_actor));
        ui.pending_ops = 3;
        ui.sync_failed(transport::SyncHold::SubscriptionRequired.into());
        assert!(!ui.needs_sign_in && ui.dirty);
        assert_eq!(ui.pending_ops, 3);
        assert!(ui.online_status().contains("Cloud plan"));
    }

    #[test]
    fn rejected_request_keeps_edits_and_requires_an_explicit_retry() {
        let mut ui = CloudUi::new(&Profile::default());
        ui.active_actor = "a".repeat(64);
        ui.account = Some(identity(&ui.active_actor));
        ui.pending_ops = 3;
        ui.sync_failed(transport::SyncHold::UpdateRequired.into());
        assert!(ui.sync_hold == Some(transport::SyncHold::UpdateRequired) && !ui.needs_sign_in);
        assert_eq!(ui.pending_ops, 3);
        assert!(ui.online_status().contains("Update Hall Pass"));
    }

    #[test]
    fn timeout_retry_keeps_the_actor_and_its_pending_work() {
        let actor = "c".repeat(64);
        let mut ui = CloudUi::new(&Profile::default());
        ui.active_actor = actor.clone();
        ui.account = Some(identity(&actor));
        ui.pending_ops = 3;
        ui.needs_sign_in = true;
        ui.sign_in_failed(
            anyhow::anyhow!("Sign-in timed out."),
            CloudAct::Resume(actor.clone()),
        );
        assert_eq!(ui.retry, Some(CloudAct::Resume(actor.clone())));
        assert_eq!(ui.active_actor, actor);
        assert_eq!(ui.pending_ops, 3);
        let message = ui.error.as_ref().unwrap();
        assert!(message.contains("timed out"));
        assert!(ui.online_status().contains("Retry sign-in"));
        assert!(!ui.online_status().contains("timed out"));
        assert!(
            ui.technical_detail()
                .is_some_and(|detail| detail.contains("timed out"))
        );
    }

    #[test]
    fn reauthentication_keeps_the_live_profile_and_queue() {
        let actor = "a".repeat(64);
        let mut profile = Profile::default();
        profile.drafts.insert(
            "org.hallpass.general/exercise/ge01-tank-change-checkpoint".into(),
            "offline".into(),
        );
        let mut state = CloudUi::new(&profile);
        state.active_actor = actor.clone();
        state.account = Some(identity(&actor));
        state.pending_ops = 3;
        state.sync_failed(anyhow::anyhow!("offline"));
        assert!(!state.needs_sign_in);
        state.sync_failed(transport::SignInRequired.into());
        assert!(state.needs_sign_in && state.signed_in_here());
        assert_eq!(state.pending_ops, 3);
        state
            .prefs
            .methods
            .insert(actor.clone(), transport::Provider::Google);
        profile.drafts.insert(
            "org.hallpass.general/exercise/ge01-tank-change-checkpoint".into(),
            "typed during login".into(),
        );
        state.accept_account(identity(&actor), Some(Profile::default()));
        assert!(state.pending_switch.is_none() && state.merge.is_none());
        assert_eq!(state.active_actor, actor);
        assert!(!state.needs_sign_in && state.signed_in_here());
        assert_eq!(state.pending_ops, 3);
        assert!(state.needs_snapshot(&profile, false));
        assert_eq!(
            state.saved_profile.drafts["org.hallpass.general/exercise/ge01-tank-change-checkpoint"],
            "offline"
        );
        assert!(state.identity().contains("Google"));
    }

    #[test]
    fn import_waits_for_the_final_local_draft() {
        let actor = "b".repeat(64);
        let mut local = Profile::default();
        let mut state = CloudUi::new(&local);
        state.accept_account(identity(&actor), None);
        assert!(state.merge.is_none());
        assert!(state.pending_switch.is_some());
        let key = "org.hallpass.general/exercise/ge01-tank-change-checkpoint";
        local.drafts.insert(key.into(), "日本語".into());
        state.take_saved_switch(&local).unwrap();
        let prompt = state.merge.unwrap();
        assert!(prompt.fresh);
        assert_eq!(prompt.local.drafts[key], "日本語");
    }

    #[test]
    fn returning_method_is_discoverable_without_storing_email_and_merge_needs_consent() {
        let actor = "b".repeat(64);
        let mut local = Profile::default();
        local.drafts.insert(
            "org.hallpass.general/exercise/ge01-tank-change-checkpoint".into(),
            "on this device".into(),
        );
        let mut state = CloudUi::new(&local);
        state
            .prefs
            .methods
            .insert(actor.clone(), transport::Provider::Google);
        let encoded = serde_json::to_string(&state.prefs).unwrap();
        assert!(!encoded.contains("reader@example.test"));
        state.prefs = serde_json::from_str(&encoded).unwrap();
        let mut restored = identity(&actor);
        restored.provider = transport::Provider::Unknown;
        state.accept_account(restored, None);
        state.take_saved_switch(&local).unwrap();
        assert!(state.identity().contains("Google"));
        assert_eq!(state.active_actor, "local");
        let prompt = state.merge.unwrap();
        assert_eq!(prompt.actor, actor);
        assert_eq!(
            prompt.local.drafts["org.hallpass.general/exercise/ge01-tank-change-checkpoint"],
            "on this device"
        );
        assert!(prompt.cloud.unwrap().drafts.is_empty());
    }

    #[test]
    fn merge_issues_a_certificate_when_the_two_parts_complete_a_path() {
        let module: hall_pass::Module = serde_json::from_str(include_str!(
            "../../marketplace/packages/org.hallpass.quantum.json"
        ))
        .unwrap();
        let first = chrono::NaiveDate::from_ymd_opt(2026, 12, 2).unwrap();
        let last = chrono::NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
        let mut cloud = Profile::default();
        let mut local = Profile::default();
        let mut lessons = module.ordered();
        local
            .completed
            .insert(module.credit(lessons.next().unwrap()), first);
        for lesson in lessons {
            cloud.completed.insert(module.credit(lesson), last);
        }
        assert!(
            merge_profiles(&Profile::default(), &local)
                .credentials
                .is_empty()
        );
        assert!(
            merge_profiles(&cloud, &Profile::default())
                .credentials
                .is_empty()
        );
        let merged = merge_profiles(&cloud, &local);
        assert_eq!(merged.credentials.len(), 1);
        assert_eq!(merged.credentials[&module.id], last);
        assert_eq!(
            merged.certificate_titles[&module.id],
            format!("{}   ·   v{}", module.title, module.version)
        );
        assert_eq!(merge_profiles(&merged, &local), merged);
    }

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
        let (id, alternate) = merged.draft_conflicts.first_key_value().unwrap();
        assert!(alternate.from_device);
        assert_eq!(alternate.text, "local");
        let (restored, _) = bridge::resolve_draft(&merged, id, true).unwrap();
        assert_eq!(restored.drafts[first], "local");
        assert!(restored.draft_conflicts.is_empty());
        assert_eq!(cloud.drafts[first], "cloud");
        assert!(merged.completed.contains_key(first));
        assert!(merged.completed.contains_key(second));
        assert_eq!(merged.drafts.get(first).map(String::as_str), Some("cloud"));
        assert_eq!(
            merged.drafts.get(second).map(String::as_str),
            Some("local only")
        );
    }

    #[test]
    fn collision_without_other_edits_still_prompts_and_warns_about_conflicts() {
        let mut cloud = Profile::default();
        let mut local = Profile::default();
        cloud.drafts.insert("one".into(), "cloud".into());
        local.drafts.insert("one".into(), "device".into());
        let actor = "a".repeat(64);
        let mut ui = CloudUi::new(&local);
        ui.accept_account(identity(&actor), Some(cloud.clone()));
        ui.take_saved_switch(&local).unwrap();
        assert!(ui.merge.is_some());
        ui.active_actor = actor;
        ui.dirty = false;
        ui.saved_profile = merge_profiles(&cloud, &local);
        assert!(!ui.online_status().starts_with("Synced"));
    }

    #[test]
    fn empty_cloud_imports_local_profile_exactly() {
        let local = Profile {
            name: "Learner".into(),
            large: true,
            ..Default::default()
        };
        let merged = merge_profiles(&Profile::default(), &local);
        assert_eq!(merged, local);
    }

    #[test]
    fn poll_preserves_edits_retries_and_initial_snapshots() {
        let mut p = Profile::default();
        let mut cloud = CloudUi::new(&p);
        assert!(!cloud.needs_snapshot(&p, false));
        assert!(cloud.needs_snapshot(&p, true));
        cloud.dirty = true;
        assert!(cloud.needs_snapshot(&p, false));
        cloud.dirty = false;
        p.drafts.insert("lesson".into(), "new edit".into());
        assert!(cloud.needs_snapshot(&p, false));
    }

    #[test]
    fn idle_requires_an_empty_round_trip_at_the_same_cursor() {
        use serde_json::json;
        let reply = json!({"cursor":7,"more":false,"changes":[],"acked":[],"rejected":[]});
        assert!(SyncPoll::new(7, 0, reply.clone()).idle);
        assert!(!SyncPoll::new(6, 0, reply.clone()).idle);
        assert!(!SyncPoll::new(7, 1, reply.clone()).idle);
        for key in ["changes", "acked", "rejected", "more", "cursor"] {
            for value in [json!(null), json!([{}]), json!(true)] {
                let mut changed = reply.clone();
                changed[key] = value;
                assert!(!SyncPoll::new(7, 0, changed).idle);
            }
        }
    }
}

#[cfg(test)]
mod idle_bench;
