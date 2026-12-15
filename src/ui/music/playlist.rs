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
    Preview,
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
    Embed(String),
}
#[derive(Default)]
pub(super) struct Browser {
    pub(super) view: View,
    pub(super) from_studio: bool,
    shelf: moods::Shelf,
    from_shelf: bool,
    notice: Option<&'static str>,
    pending: Option<Arc<AtomicBool>>,
    queue: Vec<Track>,
    queue_at: Option<Instant>,
    #[cfg(target_os = "macos")]
    pub(super) grant: Option<Arc<spotify::Grant>>,
    #[cfg(target_os = "macos")]
    mounted: std::cell::Cell<bool>,
}
impl Drop for Browser {
    fn drop(&mut self) {
        self.cancel()
    }
}
impl Browser {
    pub fn reset(&mut self) {
        self.back();
        self.changed_track();
        #[cfg(target_os = "macos")]
        {
            self.grant = None;
        }
    }
    pub fn previous(&mut self) {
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
        self.notice
    }
    pub fn visible(&self) -> bool {
        !matches!(self.view, View::Player | View::Queue)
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
const TOP: f32 = 50.;
const BASE: f32 = 48.;
pub(super) const PAD: f32 = 12.;
pub(super) fn available_height() -> f32 {
    // Stay clear of the title bar, including native macOS traffic lights.
    viewport().height - layout::STUDY_BAR - space::XS - layout::HEADER
}
fn height(embedded: bool) -> f32 {
    let maximum = available_height().min(550.);
    // Spotify switches to its compact player below the full list height.
    if embedded && maximum < TOP + 352. + BASE {
        TOP + 152. + BASE
    } else {
        maximum
    }
}

#[cfg(target_os = "macos")]
impl Player {
    // Always detach when a page, service, or panel changes, including Escape.
    pub fn sync_embed(&self, w: &Window) {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        unsafe extern "C" {
            fn hp_playlist(
                host: *mut std::ffi::c_void,
                key: *const std::ffi::c_char,
                x: f64,
                y: f64,
                width: f64,
                height: f64,
            );
        }
        if !self.browser.mounted.get() && !matches!(self.browser.view, View::Embed(_)) {
            return;
        }
        let Ok(handle) = HasWindowHandle::window_handle(w) else {
            return;
        };
        let RawWindowHandle::AppKit(host) = handle.as_raw() else {
            return;
        };
        let id = match &self.browser.view {
            View::Embed(id) if self.open && !offline() => std::ffi::CString::new(id.as_str()).ok(),
            _ => None,
        };
        self.browser.mounted.set(id.is_some());
        let top = viewport().height - layout::STUDY_BAR - space::XS - height(true) + TOP;
        // SAFETY: GPUI owns this NSView throughout main-thread render. The
        // synchronous native method copies the strictly validated identifier.
        unsafe {
            hp_playlist(
                host.ns_view.as_ptr(),
                id.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
                (space::MD + PAD) as f64,
                top as f64,
                (WIDTH - 2. * PAD) as f64,
                (height(true) - TOP - BASE) as f64,
            )
        }
    }
}

impl Hall {
    pub(super) fn browse(&mut self, action: Action, w: &mut Window, cx: &mut Cx) {
        let player = &mut self.player;
        let service = player.service;
        let browser = &mut player.browser;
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
            Action::Pick(i) => {
                if let Some((id, _, _)) = browser.shelf.item(i) {
                    browser.from_shelf = true;
                    browser.view = View::Embed(id.to_owned());
                }
            }
            #[cfg(target_os = "macos")]
            Action::Pin => {
                let Some(id) = cx
                    .read_from_clipboard()
                    .and_then(|v| v.text())
                    .and_then(|s| spotify::playlist_id(&s))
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
            Action::Add | Action::Preview | Action::Paste if offline() => {
                browser.notice =
                    Some("Offline mode is on. Spotify playlists need an internet connection.");
            }
            Action::Add => cx.open_url(SHARE),
            #[cfg(target_os = "macos")]
            Action::Preview => browser.view = View::Embed(FLOW.into()),
            #[cfg(target_os = "macos")]
            Action::Paste => {
                if let Some(id) = cx
                    .read_from_clipboard()
                    .and_then(|v| v.text())
                    .and_then(|s| spotify::playlist_id(&s))
                {
                    browser.view = View::Embed(id)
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
                let Some(client) = spotify::client_id() else {
                    return;
                };
                let grant = browser.grant.clone().filter(|t| t.current());
                let login = if grant.is_none() {
                    if !matches!(action, Action::Authorize) {
                        return;
                    }
                    let Some((login, url)) = spotify::Login::start(client, false) else {
                        browser.notice =
                            Some("Couldn’t start Spotify authorization. Paste a link instead.");
                        return;
                    };
                    cx.open_url(url.as_str());
                    Some(login)
                } else {
                    None
                };
                let token = browser.request();
                let track = player.playback.id.clone();
                cx.spawn_in(w, async move |this, cx| {
                    let cancel = token.clone();
                    let result = cx
                        .background_executor()
                        .spawn(async move {
                            let grant = match login {
                                Some(login) => login.finish(cancel)?,
                                None => grant.ok_or("Connect to Spotify again.")?,
                            };
                            let response = spotify::lookup(&grant, &track)?;
                            Ok((grant, response))
                        })
                        .await;
                    let _ = this.update(cx, |s, cx| {
                        if token.load(Ordering::Relaxed) {
                            return;
                        }
                        let browser = &mut s.player.browser;
                        browser.pending = None;
                        browser.view = View::Choose;
                        match result {
                            Ok((grant, context)) => {
                                browser.grant = Some(grant);
                                browser.queue = context.queue;
                                browser.queue_at = Some(Instant::now());
                                if let Some(id) = context.playlist {
                                    browser.view = View::Embed(id)
                                } else {
                                    browser.notice =
                                        Some("Spotify couldn’t identify a playlist for this track.")
                                }
                            }
                            Err(reason) => {
                                browser.queue.clear();
                                browser.queue_at = None;
                                browser.notice = Some(reason);
                            }
                        }
                        cx.notify()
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
impl Player {
    pub fn recommendation(&self, cx: &Cx) -> Div {
        let c = colors();
        col()
            .flex_none()
            .gap(px(space::XS))
            .child(rule())
            .child(
                row()
                    .gap(px(space::XS))
                    .child(
                        img(cover::record())
                            .size(px(48.))
                            .rounded(px(look().corner(9.))),
                    )
                    .child(col().child(title(NAME, ty::BODY)).child(txt(
                        "Recommended study playlist on Spotify",
                        ty::META,
                        c.soft,
                    ))),
            )
            .child(
                row()
                    .gap(px(space::SM))
                    .child(button(
                        cx,
                        "Add our playlist",
                        "external-link",
                        act(Action::Add),
                        false,
                    ))
                    .when(cfg!(target_os = "macos"), |r| {
                        r.child(link(cx, "Study playlists", act(Action::Moods)))
                    }),
            )
    }
    pub fn playlist_panel(&self, cx: &Cx) -> Div {
        let b = &self.browser;
        let c = colors();
        let name = match &b.view {
            View::Moods => "Study playlists",
            View::Page(page) => &page.name,
            View::Embed(id) if id == FLOW => NAME,
            View::Embed(id) => b
                .shelf
                .index(id)
                .and_then(|i| b.shelf.item(i))
                .map_or("Spotify playlist", |p| p.1),
            _ => "Current playlist",
        };
        let embedded = matches!(b.view, View::Embed(_));
        let limit = px(height(embedded) - 2. * PAD - 2.);
        let mut panel = col()
            .max_h(limit)
            .when(embedded, |v| v.h(limit))
            .gap(px(6.))
            .child(
                row()
                    .gap(px(space::XS))
                    .flex_none()
                    .child(small(
                        cx,
                        if b.from_shelf {
                            "Back to playlists"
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
        match &b.view {
            View::Moods => body = b.shelf.list(cx, b.notice),
            View::Embed(id) => {
                let url = format!("https://open.spotify.com/playlist/{id}");
                return panel
                    .child(col().flex_1().justify_center().child(txt(
                        "If the playlist won’t load, check your connection or open it in Spotify.",
                        ty::CONTROL,
                        c.soft,
                    )))
                    .child(
                        row()
                            .justify_between()
                            .when(id == FLOW, |r| {
                                r.child(txt("Save with + in Spotify", ty::META, c.soft))
                                    .child(link(cx, "Add our playlist", act(Action::Add)))
                            })
                            .when(id != FLOW, |r| {
                                r.child(link(cx, "Study playlists", act(Action::Moods)))
                                    .child(link(cx, "Open in Spotify", Act::Link(url)))
                            }),
                    );
            }
            View::Loading => {
                body = body.child(txt("Waiting for the music service…", ty::CONTROL, c.soft))
            }
            View::Page(page) => {
                let end = page.offset + page.rows.len();
                panel = panel.child(
                    row()
                        .flex_none()
                        .justify_between()
                        .when(page.offset > 0, |v| {
                            v.child(small(
                                cx,
                                "Previous tracks",
                                "chevron-left",
                                Action::ApplePage(page.offset.saturating_sub(20)),
                            ))
                        })
                        .child(txt(
                            format!("{}–{end} of {} tracks", page.offset + 1, page.total),
                            ty::META,
                            c.soft,
                        ))
                        .when(end < page.total, |v| {
                            v.child(small(
                                cx,
                                "More tracks",
                                "chevron-right",
                                Action::ApplePage(end),
                            ))
                        }),
                );
                body = body.child(tracks(&page.rows, page.offset, false))
            }
            _ => {
                if let Some(notice) = b.notice {
                    body = body.child(
                        txt(notice, ty::CONTROL, c.soft)
                            .id("playlist-status")
                            .role(Role::Status),
                    )
                }
                if self.service == Some(Service::Spotify) {
                    #[cfg(target_os = "macos")]
                    if !offline() && spotify::client_id().is_some() {
                        body = body
                            .child(txt(
                                "Allow read-only access to find this playlist and see what’s next.",
                                ty::CONTROL,
                                c.soft,
                            ))
                            .child(row().child(button(
                                cx,
                                "Look up with Spotify",
                                "list-music",
                                act(Action::Authorize),
                                false,
                            )))
                            .child(rule());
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
        panel.child(
            div()
                .id((
                    "playlist-tracks",
                    match &b.view {
                        View::Page(page) => page.offset,
                        _ => 0,
                    },
                ))
                .overflow_y_scroll()
                .flex_initial()
                .min_h_0()
                .child(body),
        )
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
        browser.view = View::Embed(super::FLOW.into());
        browser.changed_track();
        assert!(!browser.has_queue() && browser.visible());
    }
}
