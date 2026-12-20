use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

pub const FLOW: &str = "5DFfo2cy4jdgz6F6RZuOJy";
pub const NAME: &str = "Hall Pass: Flow State";
pub const SHARE: &str =
    "https://open.spotify.com/playlist/5DFfo2cy4jdgz6F6RZuOJy?si=dfbba4913a684abb";

#[derive(Clone, Copy)]
pub enum Action {
    Back,
    #[cfg(target_os = "macos")]
    Studio(studio::Command),
    Moods,
    Pick(usize),
    Pin,
    Unpin(usize),
    Current,
    Add,
    #[cfg(target_os = "macos")]
    StartBackground,
    Flow,
    #[cfg(target_os = "macos")]
    Fetch(usize),
    #[cfg(target_os = "macos")]
    Play(Option<usize>),
    Paste,
    Queue,
    ApplePage(usize),
    #[cfg(target_os = "macos")]
    Authorize,
}

#[derive(Deserialize)]
pub(super) struct Track {
    pub title: String,
    pub artist: String,
    pub current: bool,
}
#[derive(Deserialize)]
pub(super) struct Page {
    name: String,
    total: usize,
    offset: usize,
    rows: Vec<Track>,
}

#[derive(Default)]
pub(super) enum View {
    #[cfg(target_os = "macos")]
    Studio,
    #[default]
    Player,
    Choose,
    Moods,
    Loading,
    Page(Page),
    Queue,
    #[cfg(target_os = "macos")]
    Tracks(SpotifyTracks),
}
#[derive(Default)]
pub(super) struct Browser {
    pub(super) view: View,
    pub(super) from_studio: bool,
    shelf: moods::Shelf,
    from_shelf: bool,
    pub(super) preference_error: bool,
    pub(super) storage_error: Option<&'static str>,
    #[cfg(target_os = "macos")]
    forgetting: bool,
    #[cfg(target_os = "macos")]
    restoring: bool,
    notice: Option<&'static str>,
    pending: Option<Arc<AtomicBool>>,
    queue: Vec<Track>,
    queue_at: Option<Instant>,
    #[cfg(target_os = "macos")]
    pub(super) signing_in: Option<Arc<AtomicBool>>,
    #[cfg(target_os = "macos")]
    pub(super) grant: Option<Arc<spotify::Grant>>,
}
impl Drop for Browser {
    fn drop(&mut self) {
        self.cancel();
        #[cfg(target_os = "macos")]
        self.cancel_login();
    }
}
impl Browser {
    pub fn reset(&mut self) {
        self.back();
        self.changed_track();
        #[cfg(target_os = "macos")]
        {
            self.cancel_login();
            if let Some(grant) = self.grant.take() {
                grant.disconnect()
            }
        }
    }
    pub fn previous(&mut self) {
        self.cancel();
        #[cfg(target_os = "macos")]
        if self.from_studio {
            self.from_studio = false;
            self.view = View::Studio;
            return;
        }
        if self.from_shelf {
            self.back();
            self.view = View::Moods;
        } else {
            self.back()
        }
    }
    fn cancel(&mut self) {
        self.shelf.loading = false;
        if let Some(cancel) = self.pending.take() {
            cancel.store(true, Ordering::Relaxed)
        }
    }
    pub fn back(&mut self) {
        self.cancel();
        self.view = View::Player;
        self.from_studio = false;
        self.from_shelf = false;
        self.notice = None
    }
    pub fn changed_track(&mut self) {
        self.queue.clear();
        self.queue_at = None;
        if matches!(self.view, View::Queue | View::Page(_) | View::Loading) {
            self.back();
        }
    }
    fn request(&mut self) -> Arc<AtomicBool> {
        self.cancel();
        let flag = Arc::new(AtomicBool::new(false));
        self.pending = Some(flag.clone());
        self.view = View::Loading;
        flag
    }
    pub fn notice(&self) -> Option<&'static str> {
        #[cfg(target_os = "macos")]
        if let Some(t) = self.grant.as_ref().and_then(|g| g.warning()) {
            return Some(t);
        }
        self.notice.or(self.storage_error).or(self
            .preference_error
            .then_some("Couldn’t save the player choice for next time."))
    }
    pub fn visible(&self) -> bool {
        !matches!(self.view, View::Player | View::Queue)
    }
    #[cfg(feature = "visual-tests")]
    pub fn sample_spotify(&mut self) {
        assert!(home().join(".test-profile").is_file());
        self.view = View::Tracks(SpotifyTracks {
            id: FLOW.into(),
            name: "Study session · Sample".into(),
            offset: 0,
            more: false,
            items: [
                "Courtyard in winter",
                "Evening light",
                "First light",
                "Rain on the glass",
                "Interlude",
                "Night train",
            ]
            .iter()
            .enumerate()
            .map(|(i, &name)| spotify::Item {
                id: format!("{i:022}"),
                name: name.into(),
                detail: "Hall Pass sample session".into(),
                track: true,
                art: String::new(),
            })
            .collect(),
        });
    }
    #[cfg(feature = "visual-tests")]
    pub fn sample_queue(&mut self) {
        self.queue_at = Some(Instant::now());
        self.queue = [
            "Evening light",
            "First light",
            "Rain on the glass",
            "Interlude",
        ]
        .into_iter()
        .map(|name| Track {
            title: name.into(),
            artist: "Hall Pass sample session".into(),
            current: false,
        })
        .collect()
    }
    pub fn queue_open(&self) -> bool {
        matches!(self.view, View::Queue)
    }
    pub fn queue_rows(&self, compact: bool) -> impl IntoElement + use<> {
        div()
            .id("upcoming-tracks")
            .flex_none()
            .max_h(px(if compact { 61. } else { 153. }))
            .overflow_y_scroll()
            .child(tracks(&self.queue, 0, compact))
    }
    pub fn expire_queue(&mut self) -> bool {
        if self.queue.is_empty() || self.has_queue() {
            return false;
        }
        self.queue.clear();
        self.queue_at = None;
        if self.queue_open() {
            self.view = View::Player;
        }
        true
    }
    pub fn has_queue(&self) -> bool {
        !self.queue.is_empty()
            && self
                .queue_at
                .is_some_and(|at| at.elapsed() < Duration::from_secs(60))
    }
    #[cfg(feature = "visual-tests")]
    pub fn sample(&self) -> (bool, usize) {
        (
            matches!(self.view, View::Choose),
            match &self.view {
                View::Page(p) => p.rows.len(),
                _ => 0,
            },
        )
    }
}

fn apple(offset: usize) -> Option<Page> {
    #[cfg(feature = "visual-tests")]
    if std::env::var_os("HALL_PASS_SMOKE").is_some() {
        assert!(home().join(".test-profile").is_file());
        return Some(Page {
            name: "Hall Pass sample playlist".into(),
            total: 3,
            offset: 0,
            rows: ["Courtyard in winter", "Evening light", "First light"]
                .into_iter()
                .enumerate()
                .map(|(i, t)| Track {
                    title: t.into(),
                    artist: "Hall Pass sample session".into(),
                    current: i == 0,
                })
                .collect(),
        });
    }
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("/usr/bin/osascript")
            .args([
                "-l",
                "JavaScript",
                "-e",
                include_str!("../player.js"),
                Service::Apple.bundle(),
                "playlist",
                &offset.to_string(),
            ])
            .output()
            .ok()?;
        let page: Page = serde_json::from_slice(&output.stdout).ok()?;
        (page.offset == offset && page.rows.len() <= 20 && page.total >= offset + page.rows.len())
            .then_some(page)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = offset;
        None
    }
}

pub(super) const WIDTH: f32 = 400.;

pub(super) const PAD: f32 = 12.;
pub(super) fn available_height() -> f32 {
    // Stay clear of the title bar, including native macOS traffic lights.
    viewport().height - layout::STUDY_BAR - space::XS - layout::HEADER
}
#[cfg(target_os = "macos")]
pub(super) struct SpotifyTracks {
    id: String,
    name: String,
    offset: usize,
    items: Vec<spotify::Item>,
    more: bool,
}
#[cfg(target_os = "macos")]
impl Browser {
    fn cancel_login(&mut self) {
        if let Some(flag) = self.signing_in.take() {
            flag.store(true, Ordering::Release);
        }
    }
    pub(super) fn login(&mut self, w: &mut Window, cx: &mut Cx) {
        self.connect(false, w, cx)
    }
    pub(super) fn forget(&mut self, cx: &mut Cx) {
        self.storage_error = None;
        if self.forgetting || std::env::var_os("HALL_PASS_SMOKE").is_some() {
            return;
        }
        let Some(client) = spotify::client_id() else {
            return;
        };
        self.forgetting = true;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { keychain::Slot::for_client(&client).clear() })
                .await;
            let _ = this.update(cx, |s, cx| {
                let b = &mut s.player.browser;
                b.forgetting = false;
                b.storage_error = result.err();
                if let Err(t) = result
                    && !s.plugins.music
                {
                    s.settings.error = t.into()
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub(super) fn restore(&mut self, w: &mut Window, cx: &mut Cx) {
        if self.grant.is_none()
            && self.storage_error.is_none()
            && std::env::var_os("HALL_PASS_SMOKE").is_none()
        {
            self.connect(true, w, cx)
        }
    }
    pub(super) fn connecting_message(&self) -> &'static str {
        if self.restoring {
            "Connecting to Spotify…"
        } else {
            "Finish signing in with Spotify in your browser…"
        }
    }
    fn connect(&mut self, restore: bool, w: &mut Window, cx: &mut Cx) {
        if self.signing_in.is_some() || self.forgetting || offline() {
            return;
        }
        let Some(client) = spotify::client_id() else {
            return;
        };
        let login = if restore {
            None
        } else {
            let Some((login, url)) = spotify::Login::start(client.clone()) else {
                self.notice = Some("Couldn’t start Spotify sign-in. Try again.");
                return;
            };
            cx.open_url(url.as_str());
            Some(login)
        };
        let cancel = Arc::new(AtomicBool::new(false));
        self.restoring = restore;
        self.signing_in = Some(cancel.clone());
        self.notice = None;
        cx.notify();
        cx.spawn_in(w, async move |this, cx| {
            let guard = cancel.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    match login {
                        Some(l) => l.finish(cancel, true).map(Some),
                        None => spotify::restore(client),
                    }
                })
                .await;
            let _ = cx.update(|w, cx| {
                this.update(cx, |s, cx| {
                    let b = &mut s.player.browser;
                    if !b
                        .signing_in
                        .as_ref()
                        .is_some_and(|active| Arc::ptr_eq(active, &guard))
                    {
                        return;
                    }
                    b.signing_in = None;
                    cx.notify();
                    match result {
                        Err(reason) if restore => b.storage_error = Some(reason),
                        Err(reason) => b.notice = Some(reason),
                        Ok(None) => {}
                        Ok(Some(grant)) => {
                            b.storage_error = None;
                            b.grant = Some(grant);
                            b.notice = None;
                            // Resume only the currently visible surface, even after navigation.
                            match &b.view {
                                View::Tracks(page) => b.open_tracks(
                                    page.id.clone(),
                                    page.name.clone(),
                                    page.offset,
                                    false,
                                    w,
                                    cx,
                                ),
                                View::Studio => s.studio_command(studio::Command::Library, w, cx),
                                View::Choose => s.browse(Action::Current, w, cx),
                                _ => {}
                            }
                            s.player.refresh_queue(cx);
                        }
                    }
                })
            });
        })
        .detach()
    }
    pub(super) fn open_tracks(
        &mut self,
        id: String,
        name: String,
        offset: usize,
        authorize: bool,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        self.cancel();
        self.notice = None;
        self.view = View::Tracks(SpotifyTracks {
            id: id.clone(),
            name,
            offset,
            items: vec![],
            more: false,
        });
        let Some(grant) = self.grant.clone().filter(|g| g.current()) else {
            if authorize {
                self.login(w, cx)
            } else {
                self.restore(w, cx)
            }
            return;
        };
        let token = Arc::new(AtomicBool::new(false));
        self.pending = Some(token.clone());
        cx.spawn_in(w, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { grant.request(spotify::Request::Tracks(id, offset)) })
                .await;
            let _ = this.update(cx, |s, cx| {
                let b = &mut s.player.browser;
                if token.load(Ordering::Relaxed) {
                    return;
                }
                let View::Tracks(page) = &mut b.view else {
                    return;
                };
                b.pending = None;
                match result {
                    Ok(spotify::Reply::Page(items, more)) => {
                        if items.is_empty() {
                            b.notice = Some("No playable tracks on this page.")
                        }
                        page.items = items;
                        page.more = more;
                    }
                    Err(t) => b.notice = Some(t),
                    _ => b.notice = Some("Spotify couldn’t share these tracks."),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
#[cfg(target_os = "macos")]
impl Player {
    pub(super) fn transport_notice(&self) -> Option<&'static str> {
        if let Some(text) = self.start_notice {
            return Some(text);
        }
        match (self.service, &self.playback.state) {
            (Some(Service::Spotify), State::Closed) => {
                Some("Spotify is closed. Start it in the background to play here.")
            }
            (Some(Service::Spotify), State::Opening) => Some("Connecting to Spotify…"),
            (Some(Service::Apple), State::Playing) => {
                Some("Pause Apple Music before starting Spotify.")
            }
            (Some(Service::Spotify), State::Denied) => {
                Some("Allow Spotify control in System Settings → Privacy & Security → Automation.")
            }
            (Some(Service::Spotify), State::Missing) => {
                Some("Install Spotify for Mac to play music.")
            }
            (Some(Service::Spotify), State::Error) => {
                Some("Open Spotify and check your connection before retrying.")
            }
            _ => None,
        }
    }
    fn library_connected(&self) -> bool {
        let connected = self.browser.grant.as_ref().is_some_and(|g| g.current());
        #[cfg(feature = "visual-tests")]
        let connected = connected || std::env::var_os("HALL_PASS_SMOKE").is_some();
        connected
    }
    pub(super) fn can_start_spotify(&self) -> bool {
        self.library_connected()
            && spotify_transport_available()
            && !matches!(
                (self.service, &self.playback.state),
                (Some(Service::Apple), State::Playing)
                    | (
                        Some(Service::Spotify),
                        State::Missing | State::Closed | State::Denied | State::Opening
                    )
            )
    }
}

impl Hall {
    pub(super) fn browse(&mut self, action: Action, w: &mut Window, cx: &mut Cx) {
        let player = &mut self.player;
        let service = player.service;
        let browser = &mut player.browser;
        #[cfg(target_os = "macos")]
        if let Action::Play(index) = action {
            if let View::Tracks(page) = &browser.view {
                let list = page.id.clone();
                if let Some(i) = index {
                    if let Some(item) = page.items.get(i) {
                        let id = item.id.clone();
                        self.start_spotify(&id, true, Some(&list), w, cx);
                    }
                } else {
                    self.start_spotify(&list, false, None, w, cx)
                }
            }
            return;
        }
        browser.cancel();
        browser.notice = None;
        match action {
            #[cfg(target_os = "macos")]
            Action::Studio(command) => self.studio_command(command, w, cx),
            Action::Moods => {
                browser.shelf = moods::Shelf::load();
                browser.view = View::Moods;
                browser.from_shelf = false;
            }
            Action::Unpin(i) => {
                if browser.shelf.removing == Some(i) {
                    browser.notice = Some(browser.shelf.remove(i));
                } else {
                    browser.shelf.removing = Some(i);
                }
            }
            Action::Pick(_) | Action::Pin if offline() => {
                browser.notice = Some("Spotify playlists require an internet connection.");
            }
            #[cfg(target_os = "ios")]
            Action::Pick(i) => {
                if let Some((id, _, _)) = browser.shelf.item(i) {
                    open_music(&format!("https://open.spotify.com/playlist/{id}"), cx);
                }
            }
            #[cfg(target_os = "macos")]
            Action::Pick(i) => {
                if let Some((id, name, _)) = browser.shelf.item(i) {
                    browser.from_shelf = true;
                    browser.open_tracks(id.to_owned(), name.to_owned(), 0, false, w, cx);
                }
            }
            #[cfg(target_os = "macos")]
            Action::Fetch(n) => {
                if let View::Tracks(page) = &browser.view {
                    browser.open_tracks(page.id.clone(), page.name.clone(), n, true, w, cx)
                }
            }
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            Action::Pin => {
                let Some(id) = cx
                    .read_from_clipboard()
                    .and_then(|v| v.text())
                    .and_then(|s| moods::playlist_id(&s))
                else {
                    browser.notice = Some("Copy a Spotify playlist link first.");
                    return;
                };
                if browser.shelf.index(&id).is_some() {
                    browser.notice = Some("Already in study playlists.");
                    return;
                }
                let token = Arc::new(AtomicBool::new(false));
                browser.pending = Some(token.clone());
                browser.shelf.loading = true;
                cx.spawn_in(w, async move |this, cx| {
                    let lookup = id.clone();
                    let title = cx
                        .background_executor()
                        .spawn(async move { moods::metadata(&lookup).map(|v| v.0) })
                        .await;
                    let _ = this.update(cx, |s, cx| {
                        if token.load(Ordering::Relaxed) {
                            return;
                        }
                        let b = &mut s.player.browser;
                        b.pending = None;
                        b.shelf.loading = false;
                        b.notice = Some(match title {
                            Some(name) => b.shelf.save(id, name),
                            None => "Couldn’t read this playlist. Try a public link.",
                        });
                        cx.notify()
                    });
                })
                .detach();
            }
            Action::Queue if browser.has_queue() => {
                browser.view = if browser.queue_open() {
                    View::Player
                } else {
                    View::Queue
                }
            }
            Action::Add | Action::Flow | Action::Paste if offline() => {
                browser.notice =
                    Some("Offline mode is on. Spotify playlists need an internet connection.");
            }
            #[cfg(target_os = "macos")]
            Action::StartBackground
                if service == Some(Service::Spotify) && player.playback.state == State::Closed =>
            {
                self.music(Control::Command(Verb::LaunchBackground), w, cx)
            }
            Action::Add => open_music(SHARE, cx),
            #[cfg(target_os = "macos")]
            Action::Flow => browser.open_tracks(FLOW.into(), NAME.into(), 0, false, w, cx),
            #[cfg(target_os = "macos")]
            Action::Paste => {
                if let Some(id) = cx
                    .read_from_clipboard()
                    .and_then(|v| v.text())
                    .and_then(|s| moods::playlist_id(&s))
                {
                    browser.open_tracks(id, "Spotify playlist".into(), 0, false, w, cx)
                } else {
                    browser.notice = Some(
                        "Copy a Spotify playlist link, then try again. Song and album links won’t work here.",
                    )
                }
            }
            Action::Current | Action::ApplePage(_) if service == Some(Service::Apple) => {
                let offset = if let Action::ApplePage(n) = action {
                    n
                } else {
                    0
                };
                let token = browser.request();
                cx.spawn_in(w, async move |this, cx| {
                    let page = cx.background_executor().spawn(async move { apple(offset) }).await;
                    let _ = this.update(cx, |s, cx| {
                        if token.load(Ordering::Relaxed) {
                            return;
                        }
                        let browser = &mut s.player.browser;
                        browser.pending = None;
                        if let Some(page) = page.filter(|p| !p.rows.is_empty()) {
                            browser.view = View::Page(page)
                        } else {
                            browser.view = View::Choose;
                            browser.notice = Some(
                                "Apple Music didn’t share any tracks. Try a library playlist, then refresh.",
                            );
                        }
                        cx.notify()
                    });
                }).detach();
            }
            #[cfg(target_os = "macos")]
            Action::Current | Action::Authorize if service == Some(Service::Spotify) => {
                browser.view = View::Choose;
                if offline() {
                    browser.notice = Some("Spotify playlists aren’t available in offline mode.");
                    return;
                }
                #[cfg(feature = "visual-tests")]
                if std::env::var_os("HALL_PASS_SMOKE").is_some() {
                    return;
                }
                let Some(grant) = browser.grant.clone().filter(|t| t.current()) else {
                    if matches!(action, Action::Authorize) {
                        browser.login(w, cx)
                    }
                    return;
                };
                // For a track we started, use the exact list sent to Spotify for Mac.
                // The Web API may return a different edition with an unrelated ID.
                if let Some((id, list)) = &player.selected
                    && player.playback.id.ends_with(id)
                {
                    browser.open_tracks(
                        list.clone(),
                        if list == FLOW {
                            NAME.into()
                        } else {
                            "Spotify playlist".into()
                        },
                        0,
                        false,
                        w,
                        cx,
                    );
                    return;
                }
                let token = browser.request();
                let track = player.playback.id.clone();
                cx.spawn_in(w, async move |this, cx| {
                    let result = cx
                        .background_executor()
                        .spawn(async move { spotify::lookup(&grant, &track) })
                        .await;
                    let _ = cx.update(|w, cx| {
                        this.update(cx, |s, cx| {
                            if token.load(Ordering::Relaxed) {
                                return;
                            }
                            let b = &mut s.player.browser;
                            b.pending = None;
                            b.view = View::Choose;
                            match result {
                                Ok(context) => {
                                    b.queue = context.queue;
                                    b.queue_at = Some(Instant::now());
                                    if let Some(id) = context.playlist {
                                        b.open_tracks(
                                            id,
                                            "Spotify playlist".into(),
                                            0,
                                            false,
                                            w,
                                            cx,
                                        )
                                    } else {
                                        b.notice = Some(
                                            "Spotify couldn’t identify a playlist for this track.",
                                        )
                                    }
                                }
                                Err(reason) => {
                                    b.queue.clear();
                                    b.queue_at = None;
                                    b.notice = Some(reason);
                                }
                            }
                            cx.notify();
                        })
                    });
                })
                .detach();
            }
            _ => {}
        }
    }
}

pub(super) fn act(a: Action) -> Act {
    Act::Music(Control::Browse(a))
}
pub(super) fn small(cx: &Cx, label: &str, glyph: &'static str, action: Action) -> Stateful<Div> {
    tap(cx, label.to_string(), act(action))
        .flex()
        .items_center()
        .justify_center()
        .size(px(30.))
        .rounded_full()
        .hover(|v| v.bg(rgb(colors().hover)))
        .child(icon(glyph, mark::MEDIUM, colors().ink))
}
fn tracks(items: &[Track], offset: usize, compact: bool) -> Div {
    let c = colors();
    let mut list = col().flex_none().gap(px(3.));
    for (i, track) in items.iter().enumerate() {
        list = list.child(
            row()
                .flex_none()
                .gap(px(space::XS))
                .h(px(if compact { 29. } else { 49. }))
                .px(px(space::XS))
                .rounded(px(look().corner(radius::CONTROL)))
                .when(track.current, |v| v.bg(material::fill(Level::Selected)))
                .child(
                    div()
                        .w(px(28.))
                        .flex_none()
                        .when(track.current, |v| {
                            v.child(
                                div()
                                    .id(("current-indicator", i))
                                    .child(icon("audio-lines", mark::SMALL, c.accent))
                                    .aria_label("Current track"),
                            )
                        })
                        .when(!track.current, |v| {
                            v.child(material::number(
                                (offset + i + 1).to_string(),
                                ty::META,
                                c.soft,
                            ))
                        }),
                )
                .child(
                    col()
                        .min_w_0()
                        .flex_1()
                        .child(
                            txt(track.title.clone(), ty::CONTROL, c.ink)
                                .font_weight(FontWeight::SEMIBOLD)
                                .truncate(),
                        )
                        .when(!compact && !track.artist.is_empty(), |v| {
                            v.child(txt(track.artist.clone(), ty::META, c.soft).truncate())
                        }),
                ),
        );
    }
    list
}

#[cfg(all(feature = "visual-tests", target_os = "macos"))]
thread_local! {
    static THIRD_TRACK: std::cell::Cell<Option<Bounds<Pixels>>> = const { std::cell::Cell::new(None) };
    static LAST_TRACK: std::cell::Cell<Option<Bounds<Pixels>>> = const { std::cell::Cell::new(None) };
    static TRACK_COUNT: std::cell::Cell<Option<Bounds<Pixels>>> = const { std::cell::Cell::new(None) };
}

#[cfg(all(feature = "visual-tests", target_os = "macos"))]
fn measure_playlist(
    target: &'static std::thread::LocalKey<std::cell::Cell<Option<Bounds<Pixels>>>>,
) -> impl IntoElement {
    canvas(
        move |bounds, w, _| {
            let mask = w.content_mask().bounds;
            let top_left = point(bounds.left() + px(1.), bounds.top() + px(1.));
            let bottom_right = point(bounds.right() - px(1.), bounds.bottom() - px(1.));
            target
                .set((mask.contains(&top_left) && mask.contains(&bottom_right)).then_some(bounds));
        },
        |_, _, _, _| (),
    )
    .absolute()
    .inset_0()
}

#[cfg(all(feature = "visual-tests", target_os = "macos"))]
pub(in crate::ui) fn reset_compact_playlist_bounds() {
    THIRD_TRACK.set(None);
    LAST_TRACK.set(None);
    TRACK_COUNT.set(None);
}

#[cfg(all(feature = "visual-tests", target_os = "macos"))]
pub(in crate::ui) fn compact_playlist_bounds() -> (Bounds<Pixels>, Bounds<Pixels>) {
    (
        THIRD_TRACK
            .get()
            .expect("third playlist row is missing or clipped"),
        TRACK_COUNT
            .get()
            .expect("playlist count is missing or clipped"),
    )
}

#[cfg(all(feature = "visual-tests", target_os = "macos"))]
pub(in crate::ui) fn last_playlist_bounds() -> (Bounds<Pixels>, Bounds<Pixels>) {
    (
        LAST_TRACK
            .get()
            .expect("last playlist row is missing or clipped"),
        TRACK_COUNT
            .get()
            .expect("playlist count is missing or clipped"),
    )
}

fn paging_footer(cx: &Cx, count: String, previous: Option<Action>, next: Option<Action>) -> Div {
    let count = txt(count, ty::META, colors().soft);
    #[cfg(all(feature = "visual-tests", target_os = "macos"))]
    let count = count.relative().child(measure_playlist(&TRACK_COUNT));
    col().flex_none().gap(px(4.)).child(rule()).child(
        row()
            .flex_none()
            .items_center()
            .justify_between()
            .child(
                div()
                    .w(px(30.))
                    .flex_none()
                    .when_some(previous, |v, action| {
                        v.child(small(cx, "Previous tracks", "chevron-left", action))
                    }),
            )
            .child(count)
            .child(div().w(px(30.)).flex_none().when_some(next, |v, action| {
                v.child(small(cx, "More tracks", "chevron-right", action))
            })),
    )
}
impl Player {
    #[cfg(all(feature = "visual-tests", target_os = "macos"))]
    pub(in crate::ui) fn sample_playlist_track_is_current(&self, index: usize) -> bool {
        matches!(&self.browser.view, View::Tracks(page)
            if page.items.get(index).is_some_and(|item| self.current_spotify_track(&item.id)))
    }

    pub fn recommendation(&self, cx: &Cx) -> Div {
        let c = colors();
        let action = if cfg!(target_os = "macos") {
            Action::Flow
        } else {
            Action::Add
        };
        col()
            .flex_none()
            .gap(px(space::SM))
            .child(rule())
            .child(
                tap(cx, "Browse Hall Pass: Flow State", act(action))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .p(px(10.))
                    .rounded(px(look().corner(12.)))
                    .bg(material::fill(Level::Well))
                    .hover(|v| v.bg(rgb(c.hover)))
                    .child(
                        img(cover::record())
                            .size(px(44.))
                            .rounded(px(look().corner(8.))),
                    )
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .child(title(NAME, ty::BODY).truncate())
                            .child(txt("Recommended · Spotify", ty::META, c.soft)),
                    )
                    .child(icon("chevron-right", mark::SMALL, c.soft)),
            )
            .when(cfg!(any(target_os = "macos", target_os = "ios")), |v| {
                v.child(row().child(link(cx, "All study playlists", act(Action::Moods))))
            })
    }
    pub fn playlist_panel(&self, cx: &Cx, max_height: f32) -> Div {
        let b = &self.browser;
        let c = colors();
        let name = match &b.view {
            View::Moods => "Study playlists",
            View::Page(page) => &page.name,
            #[cfg(target_os = "macos")]
            View::Tracks(page) => &page.name,
            _ => "Current playlist",
        };
        // Use the enclosing player's actual height budget, including its padding.
        let limit = px((max_height.min(550.) - 2. * PAD - 2.).max(0.));
        #[cfg(target_os = "macos")]
        let compact = limit < px(340.);
        let mut panel = col().max_h(limit).gap(px(6.)).child(
            row()
                .gap(px(space::XS))
                .flex_none()
                .child(small(
                    cx,
                    if b.from_shelf {
                        "Back to playlists"
                    } else if b.from_studio {
                        "Back to library"
                    } else {
                        "Back to player"
                    },
                    "arrow-left",
                    Action::Back,
                ))
                .child(
                    title(name.to_string(), ty::ROW_TITLE)
                        .min_w_0()
                        .flex_1()
                        .truncate(),
                )
                .child(self.close_button(cx)),
        );
        let mut body = col().gap(px(space::SM)).flex_none();
        let mut footer: Option<Div> = None;
        match &b.view {
            View::Moods => body = b.shelf.list(cx, b.notice),
            #[cfg(target_os = "macos")]
            View::Tracks(page) => {
                let mut controls = row().gap(px(8.)).flex_none().flex_wrap();
                if self.can_start_spotify() {
                    controls = controls.child(button(
                        cx,
                        "Play playlist",
                        "play",
                        act(Action::Play(None)),
                        false,
                    ));
                }
                if self.service == Some(Service::Spotify) && self.playback.state == State::Closed {
                    controls = controls.child(button(
                        cx,
                        "Start in background",
                        "headphones",
                        act(Action::StartBackground),
                        false,
                    ));
                }
                if page.id == FLOW {
                    controls = controls.child(
                        tap(cx, "Open playlist in Spotify", act(Action::Add))
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .py(px(6.))
                            .text_size(px(ty::CONTROL as f32))
                            .text_color(rgb(c.soft))
                            .hover(|v| v.text_color(rgb(c.accent)))
                            .child("Open playlist in Spotify")
                            .child(icon("external-link", mark::SMALL, c.soft)),
                    )
                }
                if self.ready() && self.service == Some(Service::Spotify) {
                    panel = panel.child(
                        row()
                            .gap(px(6.))
                            .flex_none()
                            .child(
                                txt(self.playback.label(Service::Spotify), ty::META, c.soft)
                                    .min_w_0()
                                    .flex_1()
                                    .truncate(),
                            )
                            .child(self.transport(cx, true)),
                    );
                }
                panel = panel.child(controls);
                if let Some(text) = self.transport_notice().or(b.notice()) {
                    body = body.child(txt(text, ty::META, c.soft))
                }
                if b.signing_in.is_some() {
                    body = body.child(txt(b.connecting_message(), ty::CONTROL, c.soft))
                } else if b.pending.is_some() {
                    body = body.child(txt("Waiting for Spotify…", ty::CONTROL, c.soft))
                } else if page.items.is_empty() || !self.library_connected() {
                    let signed = self.library_connected();
                    if !signed {
                        body=body.child(txt("Browse tracks with Spotify. Playing a new selection here requires Premium.",ty::META,c.soft));
                    }
                    body = body.child(row().child(button(
                        cx,
                        if signed {
                            "Retry tracks"
                        } else {
                            "Sign in with Spotify"
                        },
                        "list-music",
                        act(Action::Fetch(page.offset)),
                        false,
                    )));
                }
                let mut track_list =
                    col()
                        .flex_none()
                        .gap(px(if compact { 3. } else { space::SM }));
                for (i, item) in page.items.iter().enumerate() {
                    let current = self.current_spotify_track(&item.id);
                    let playing = current && self.playback.state == State::Playing;
                    let title = if compact && !item.detail.is_empty() {
                        format!("{} · {}", item.name, item.detail)
                    } else {
                        item.name.clone()
                    };
                    let label = col()
                        .min_w_0()
                        .flex_1()
                        .child(
                            txt(title, ty::CONTROL, if current { c.accent } else { c.ink })
                                .truncate(),
                        )
                        .when(!compact, |v| {
                            v.child(txt(item.detail.clone(), ty::META, c.soft).truncate())
                        });
                    if self.can_start_spotify() {
                        let track = tap(
                            cx,
                            format!(
                                "{} {} by {}",
                                if playing { "Pause" } else { "Play" },
                                item.name,
                                item.detail
                            ),
                            act(Action::Play(Some(i))),
                        )
                        .flex()
                        .items_center()
                        .flex_none()
                        .gap(px(10.))
                        .px(px(7.))
                        .py(px(if compact { 4. } else { 7. }))
                        .min_h(px(30.))
                        .rounded(px(9.))
                        .when(current, |v| v.bg(material::fill(Level::Selected)))
                        .hover(|v| v.bg(rgb(c.hover)))
                        .child(icon(
                            if playing { "pause" } else { "play" },
                            mark::SMALL,
                            c.soft,
                        ))
                        .child(label);
                        #[cfg(feature = "visual-tests")]
                        let track = if i == 2 {
                            track.relative().child(measure_playlist(&THIRD_TRACK))
                        } else if i + 1 == page.items.len() {
                            track.relative().child(measure_playlist(&LAST_TRACK))
                        } else {
                            track
                        };
                        track_list = track_list.child(track)
                    } else {
                        track_list = track_list.child(label.flex_none())
                    }
                }
                if !page.items.is_empty() {
                    body = body.child(track_list);
                    let end = page.offset + page.items.len();
                    let count = if page.more {
                        format!("{}–{end} tracks", page.offset + 1)
                    } else {
                        format!("{}–{end} of {end} tracks", page.offset + 1)
                    };
                    footer = Some(paging_footer(
                        cx,
                        count,
                        (page.offset > 0).then_some(Action::Fetch(page.offset.saturating_sub(20))),
                        page.more.then_some(Action::Fetch(page.offset + 20)),
                    ));
                }
            }
            View::Loading => {
                body = body.child(txt("Waiting for the music service…", ty::CONTROL, c.soft))
            }
            View::Page(page) => {
                let end = page.offset + page.rows.len();
                footer = Some(paging_footer(
                    cx,
                    format!("{}–{end} of {} tracks", page.offset + 1, page.total),
                    (page.offset > 0).then_some(Action::ApplePage(page.offset.saturating_sub(20))),
                    (end < page.total).then_some(Action::ApplePage(end)),
                ));
                body = body.child(tracks(&page.rows, page.offset, false))
            }
            _ => {
                if let Some(notice) = b.notice() {
                    body = body.child(
                        txt(notice, ty::CONTROL, c.soft)
                            .id("playlist-status")
                            .role(Role::Status),
                    )
                }
                if self.service == Some(Service::Spotify) {
                    #[cfg(target_os = "macos")]
                    if !offline() && spotify::client_id().is_some() {
                        let signed = b.grant.as_ref().is_some_and(|g| g.current());
                        if b.signing_in.is_some() {
                            body = body.child(txt(b.connecting_message(), ty::CONTROL, c.soft))
                        } else {
                            body = body
                            .child(txt(
                                if signed {"Connected to Spotify"}else{"Connect your library and queue. Starting new tracks requires Spotify Premium."},
                                ty::CONTROL,
                                c.soft,
                            ))
                            .child(row().child(button(
                                cx,
                                if signed {"Refresh playlist"}else{"Sign in with Spotify"},
                                "list-music",
                                act(Action::Authorize),
                                false,
                            )))
                            .child(rule());
                        }
                    }
                    if !offline() {
                        body = body.child(txt(
                            "In Spotify, choose Share → Copy playlist link. Paste it here to browse the tracks.",
                            ty::CONTROL, c.soft,
                        )).child(row().child(button(
                            cx, "Paste playlist link", "clipboard-paste", act(Action::Paste), false,
                        ))).child(self.recommendation(cx));
                    }
                } else {
                    body = body.child(row().child(button(
                        cx,
                        "Refresh",
                        "refresh-cw",
                        act(Action::Current),
                        false,
                    )));
                }
            }
        }
        panel = panel.child(
            div()
                .id((
                    "playlist-tracks",
                    match &b.view {
                        View::Page(page) => page.offset,
                        #[cfg(target_os = "macos")]
                        View::Tracks(page) => page.offset,
                        _ => 0,
                    },
                ))
                .overflow_y_scroll()
                .flex_initial()
                .min_h_0()
                .child(body),
        );
        if let Some(footer) = footer {
            panel = panel.child(footer);
        }
        panel
    }
}

#[cfg(target_os = "macos")]
impl Player {
    pub(super) fn refresh_queue(&self, cx: &mut Cx) {
        let track = self.playback.id.clone();
        if track.is_empty() || self.service != Some(Service::Spotify) {
            return;
        }
        let Some(grant) = self.browser.grant.clone().filter(|g| g.current()) else {
            return;
        };
        let request = grant.clone();
        let key = track.clone();
        cx.spawn(async move |this, cx| {
            let Ok(result) = cx
                .background_executor()
                .spawn(async move { spotify::lookup(&request, &key) })
                .await
            else {
                return;
            };
            let _ = this.update(cx, |s, cx| {
                let b = &mut s.player.browser;
                if s.player.playback.id == track
                    && b.grant.as_ref().is_some_and(|g| Arc::ptr_eq(g, &grant))
                {
                    b.queue = result.queue;
                    b.queue_at = Some(Instant::now());
                    cx.notify();
                }
            });
        })
        .detach()
    }
}
#[cfg(test)]
mod tests {
    use super::{Browser, Duration, Instant, Track, View};

    #[cfg(target_os = "macos")]
    #[test]
    fn navigation_keeps_login_but_disconnect_cancels_it() {
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        let pending = Arc::new(AtomicBool::new(false));
        let mut b = Browser::default();
        b.signing_in = Some(pending.clone());
        b.back();
        b.changed_track();
        assert!(!pending.load(Ordering::Acquire));
        b.reset();
        assert!(pending.load(Ordering::Acquire));
    }
    #[test]
    fn stale_or_changed_queue_is_removed_without_closing_an_unrelated_playlist() {
        let queue = || {
            vec![Track {
                title: "One".into(),
                artist: String::new(),
                current: false,
            }]
        };
        let mut browser = Browser::default();
        browser.queue = queue();
        browser.queue_at = Some(Instant::now());
        browser.view = View::Queue;
        assert!(browser.has_queue() && !browser.expire_queue());
        browser.queue_at = Some(Instant::now() - Duration::from_secs(61));
        assert!(browser.expire_queue() && !browser.queue_open());
        browser.queue = queue();
        browser.queue_at = Some(Instant::now());
        browser.view = View::Moods;
        browser.changed_track();
        assert!(!browser.has_queue() && browser.visible());
    }
}
