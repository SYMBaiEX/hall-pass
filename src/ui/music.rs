//! Native music remote. No sign-in tokens or listening history
//! enter the learner profile. Choosing a player is the only way to start it.
use super::*;
use serde::Deserialize;
mod cover;
#[cfg(target_os = "macos")]
mod events;
#[cfg(target_os = "macos")]
mod keychain;
mod moods;
#[cfg(target_os = "macos")]
pub(super) mod studio;
use std::time::Instant;
pub(super) mod playlist;
#[cfg(target_os = "macos")]
mod spotify;

const TRANSPORT_TAB_START: isize = -3;

// Universal links can hand playback to the installed iOS app. A modal
// Safari view would stop playing as soon as the learner returned to class.
fn open_music(url: &str, _cx: &mut Cx) {
    #[cfg(target_os = "ios")]
    {
        unsafe extern "C" {
            fn hp_open_music(bytes: *const u8, length: usize);
        }
        // Only fixed service URLs and validated playlist IDs reach this call.
        unsafe { hp_open_music(url.as_ptr(), url.len()) }
    }
    #[cfg(not(target_os = "ios"))]
    _cx.open_url(url);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Service {
    Spotify,
    Apple,
}

impl Service {
    fn name(self) -> &'static str {
        match self {
            Self::Spotify => "Spotify",
            Self::Apple => "Apple Music",
        }
    }
    fn web(self) -> &'static str {
        match self {
            Self::Spotify => "https://open.spotify.com/",
            Self::Apple => "https://music.apple.com/",
        }
    }
    #[cfg(target_os = "macos")]
    fn bundle(self) -> &'static str {
        match self {
            Self::Spotify => "com.spotify.client",
            Self::Apple => "com.apple.Music",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Control {
    Panel,
    Sources,
    Select(Service),
    Disconnect,
    Command(Verb),
    Download,
    Browse(playlist::Action),
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Verb {
    #[cfg(target_os = "macos")]
    Start {
        id: [u8; 22],
        track: bool,
        context: Option<[u8; 22]>,
    },
    LaunchBackground,
    Status,
    Previous,
    SetPlaying(bool),
    Next,
}

fn transport_shortcut(
    key: &str,
    modifiers: Modifiers,
    panel_focused: bool,
    playing: bool,
) -> Option<Verb> {
    if modifiers != Modifiers::default() {
        return None;
    }
    match key {
        "left" => Some(Verb::Previous),
        "right" => Some(Verb::Next),
        // Focused buttons already handle Space on key release.
        "space" if panel_focused => Some(Verb::SetPlaying(!playing)),
        _ => None,
    }
}

#[derive(Default, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum State {
    #[default]
    Opening,
    Missing,
    Closed,
    Denied,
    Error,
    Idle,
    Paused,
    Playing,
}

#[derive(Default, Debug, PartialEq, Deserialize)]
struct Playback {
    state: State,
    #[serde(default)]
    title: String,
    #[serde(default)]
    artist: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    duration: Option<u64>,
    #[serde(default)]
    position: Option<u64>,
    #[serde(default)]
    artwork: String,
}

impl Playback {
    fn ready(&self) -> bool {
        matches!(self.state, State::Idle | State::Playing | State::Paused)
    }

    fn reflect(&mut self, play: bool, age: Duration) {
        if self.state == State::Playing && age.as_secs() < 12 {
            self.position = self.position.map(|ms| {
                ms.saturating_add(age.as_millis() as u64)
                    .min(self.duration.unwrap_or(u64::MAX))
            });
        }
        self.state = if play { State::Playing } else { State::Paused };
    }

    fn same_track(&self, other: &Self) -> bool {
        self.id == other.id && self.title == other.title && self.artist == other.artist
    }
    fn label(&self, service: Service) -> String {
        let name = service.name();
        match self.state {
            State::Opening => format!("Connecting to {name}…"),
            State::Closed => format!("{name} is closed"),
            State::Missing => format!("{name} isn’t installed"),
            State::Denied => "Allow access in Automation".into(),
            State::Error => format!("Can’t reach {name}"),
            _ if self.title.is_empty() => name.into(),
            _ if self.artist.is_empty() => self.title.clone(),
            _ => format!("{}  ·  {}", self.title, self.artist),
        }
    }
}

fn popover_timing(playback: &Playback, age: Duration) -> Option<(u64, u64)> {
    let duration = playback.duration.filter(|n| *n > 0 && *n <= 86_400_000)?;
    let position = playback.position.filter(|n| *n <= duration)?;
    let elapsed = match playback.state {
        State::Playing if age <= Duration::from_secs(12) => position + age.as_millis() as u64,
        State::Paused => position,
        _ => return None,
    };
    Some((elapsed.min(duration), duration))
}

fn popover_clock(ms: u64) -> String {
    let seconds = ms / 1000;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(target_os = "macos")]
fn send(service: Service, command: Verb) -> Playback {
    #[cfg(feature = "visual-tests")]
    if std::env::var_os("HALL_PASS_SMOKE").is_some() {
        // Native window tests must never control the learner’s queue.
        assert!(home().join(".test-profile").is_file());
        return Playback {
            state: if command == Verb::SetPlaying(false) {
                State::Paused
            } else {
                State::Playing
            },
            id: match command {
                Verb::Start { id, .. } => String::from_utf8_lossy(&id).into_owned(),
                _ => String::new(),
            },
            title: match command {
                Verb::Start { .. } => "Evening light",
                Verb::Next => "Evening light",
                Verb::Previous => "First light",
                _ => "Courtyard in winter",
            }
            .into(),
            artist: "Hall Pass sample session".into(),
            duration: Some(241000),
            position: Some(67200),
            artwork: if service == Service::Spotify {
                "fixture".into()
            } else {
                String::new()
            },
        };
    }
    // Use a fixed program with separate arguments, never interpolate track metadata.
    let verb = match command {
        // Never send a track URI to the native app. Spotify brings its window
        // forward when it receives playTrack, even without activation flags.
        Verb::Start { .. } | Verb::Status => "status",
        Verb::LaunchBackground => {
            let started = std::process::Command::new("/usr/bin/open")
                .args(["-g", "-j", "-b", service.bundle()])
                .status()
                .is_ok_and(|s| s.success());
            return Playback {
                state: if started {
                    State::Opening
                } else {
                    State::Error
                },
                ..Default::default()
            };
        }
        Verb::Previous => "previous",
        Verb::SetPlaying(true) => "play",
        Verb::SetPlaying(false) => "pause",
        Verb::Next => "next",
    };
    std::process::Command::new("/usr/bin/osascript")
        .args([
            "-l",
            "JavaScript",
            "-e",
            include_str!("player.js"),
            service.bundle(),
            verb,
        ])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| serde_json::from_slice(&out.stdout).ok())
        .unwrap_or(Playback {
            state: State::Error,
            ..Default::default()
        })
}

#[cfg(not(target_os = "macos"))]
fn send(_: Service, _: Verb) -> Playback {
    Playback {
        state: State::Error,
        ..Default::default()
    }
}

#[cfg(target_os = "macos")]
fn spotify_transport_available() -> bool {
    #[cfg(feature = "visual-tests")]
    if std::env::var("HALL_PASS_SMOKE").as_deref() == Ok("music")
        && home().join(".test-profile").is_file()
    {
        return true;
    }
    !offline()
}
pub(super) struct Player {
    pub open: bool,
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    service: Option<Service>,
    playback: Playback,
    revision: u64,
    busy: bool,
    commands: std::collections::VecDeque<Verb>,
    #[cfg(target_os = "macos")]
    events: Option<events::Events>,
    #[cfg(target_os = "macos")]
    selected: Option<(String, String)>,
    start_notice: Option<&'static str>,
    browser: playlist::Browser,
    transport_timer: u64,
    popover_previous: FocusHandle,
    popover_toggle: FocusHandle,
    popover_next: FocusHandle,
    #[cfg(feature = "visual-tests")]
    pause_target: std::rc::Rc<std::cell::Cell<Option<Point<Pixels>>>>,
    sampled: Instant,
    cover: cover::Cover,
    sources: bool,
    #[cfg(target_os = "macos")]
    studio: studio::Studio,
}

impl Player {
    #[cfg(target_os = "macos")]
    pub(super) fn forget_spotify(&mut self, cx: &mut Cx) {
        self.browser.forget(cx)
    }
    #[cfg(feature = "visual-tests")]
    pub fn sample(&self) -> (Option<Service>, bool, &str) {
        (
            self.service,
            self.playback.state == State::Playing,
            &self.playback.title,
        )
    }
    #[cfg(feature = "visual-tests")]
    pub fn sample_spotify(&mut self) {
        self.browser.sample_spotify();
        self.playback.id = format!("{:022}", 0);
    }
    #[cfg(feature = "visual-tests")]
    pub fn playlist_sample(&self) -> (bool, usize) {
        self.browser.sample()
    }
    #[cfg(feature = "visual-tests")]
    pub fn example(&mut self, sample: &str, cx: &mut Cx) {
        self.cover.clear(cx);
        self.reset(Some(Service::Spotify), cx);
        self.playback = send(Service::Spotify, Verb::Status);
        self.sampled = Instant::now();
        match sample {
            "missing" => {
                self.playback = Playback {
                    state: State::Playing,
                    ..Default::default()
                }
            }
            "long" => {
                self.playback.title =
                    "In the silent courtyard of a winter garden, before the last train home".into();
                self.playback.artist =
                    "Orchestra of the night and the musicians of the conservatory".into()
            }
            "paused" => self.playback.state = State::Paused,
            "queue" => self.browser.sample_queue(),
            "plain" => self.playback.artwork.clear(),
            _ => {}
        }
        self.load_cover(cx);
        cx.notify();
    }
    #[cfg(feature = "visual-tests")]
    pub fn revealed(&self) -> bool {
        self.open
    }
    #[cfg(feature = "visual-tests")]
    pub fn clear_pause_hit_target(&self) {
        self.pause_target.set(None);
    }
    #[cfg(feature = "visual-tests")]
    pub fn pause_hit_target(&self) -> Option<Point<Pixels>> {
        self.pause_target.get()
    }
    pub fn browser_visible(&self) -> bool {
        self.browser.visible() || self.sources
    }
    pub fn back_to_music(&mut self) {
        if self.browser.visible() {
            self.browser.previous()
        } else {
            self.sources = false
        }
    }
    pub fn new(_w: &mut Window, cx: &mut Cx) -> Self {
        Self {
            open: false,
            focus: cx.focus_handle().tab_index(TRANSPORT_TAB_START - 1),
            previous: None,
            service: None,
            playback: Playback::default(),
            revision: 0,
            busy: false,
            commands: Default::default(),
            #[cfg(target_os = "macos")]
            events: None,
            #[cfg(target_os = "macos")]
            selected: None,
            start_notice: None,
            browser: playlist::Browser::default(),
            transport_timer: 0,
            popover_previous: cx
                .focus_handle()
                .tab_stop(true)
                .tab_index(TRANSPORT_TAB_START),
            popover_toggle: cx
                .focus_handle()
                .tab_stop(true)
                .tab_index(TRANSPORT_TAB_START + 1),
            popover_next: cx
                .focus_handle()
                .tab_stop(true)
                .tab_index(TRANSPORT_TAB_START + 2),
            #[cfg(feature = "visual-tests")]
            pause_target: Default::default(),
            sampled: Instant::now(),
            cover: cover::Cover::default(),
            sources: false,
            #[cfg(target_os = "macos")]
            studio: studio::Studio::default(),
        }
    }

    #[cfg(target_os = "macos")]
    fn current_spotify_track(&self, id: &str) -> bool {
        self.service == Some(Service::Spotify) && self.playback.id.rsplit(':').next() == Some(id)
    }

    fn ready(&self) -> bool {
        self.service.is_some() && self.playback.ready()
    }

    fn reset(&mut self, service: Option<Service>, _cx: &mut Cx) {
        #[cfg(target_os = "macos")]
        let keep = service.is_some()
            && (self.browser.signing_in.is_some()
                || self.browser.grant.as_ref().is_some_and(|g| g.current()));
        #[cfg(target_os = "macos")]
        let session = if keep {
            (self.browser.grant.take(), self.browser.signing_in.take())
        } else {
            (None, None)
        };
        self.browser.reset();
        #[cfg(target_os = "macos")]
        {
            if keep {
                (self.browser.grant, self.browser.signing_in) = session;
            } else {
                self.studio.clear_images(_cx);
                self.studio = studio::Studio::default();
            }
        }
        self.revision += 1;
        self.service = service;
        self.busy = false;
        self.commands.clear();
        self.start_notice = None;
        #[cfg(target_os = "macos")]
        {
            self.events = None;
            self.selected = None;
        }
        self.playback = Playback::default();
    }

    fn start_transport_timer(&mut self, w: &Window, cx: &mut Cx) {
        self.transport_timer += 1;
        let generation = self.transport_timer;
        cx.spawn_in(w, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                let visible = cx
                    .update(|w, _| w.is_visible() && w.is_window_active())
                    .unwrap_or(false);
                if this
                    .update(cx, |s, cx| {
                        let p = &mut s.player;
                        if !p.open || p.transport_timer != generation {
                            return false;
                        }
                        let expired = p.browser.expire_queue();
                        if expired
                            || visible
                                && p.playback.state == State::Playing
                                && p.playback.position.is_some()
                                && !p.browser.visible()
                                && !p.sources
                        {
                            cx.notify()
                        }
                        true
                    })
                    .ok()
                    != Some(true)
                {
                    break;
                }
            }
        })
        .detach();
    }

    fn stop_transport_timer(&mut self) {
        self.transport_timer += 1;
    }

    fn close_button(&self, cx: &Cx) -> Stateful<Div> {
        tap(cx, "Close music controls", Act::Music(Control::Panel))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(30.))
            .rounded_full()
            .hover(|v| v.bg(rgb(colors().hover)))
            .child(icon("x", mark::SMALL, colors().soft))
    }

    fn transport(&self, cx: &Cx, full: bool) -> Div {
        let control = |verb, label, glyph, primary| {
            let c = colors();
            let action = if self.ready() {
                Control::Command(verb)
            } else {
                Control::Panel
            };
            tap(cx, label, Act::Music(action))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(32.))
                .rounded_full()
                .when(primary, |v| v.bg(rgb(c.ink)).shadow(material::contact()))
                .hover(move |v| v.bg(rgb(if primary { c.accent } else { c.hover })))
                .child(icon(
                    glyph,
                    mark::SMALL,
                    if primary { c.nav } else { c.soft },
                ))
        };
        let playing = self.playback.state == State::Playing;
        row()
            .flex_none()
            .gap(px(3.))
            .when(full, |r| {
                r.child(control(
                    Verb::Previous,
                    "Previous track",
                    "skip-back",
                    false,
                ))
            })
            .child(control(
                Verb::SetPlaying(!playing),
                if !self.ready() {
                    "Choose music player"
                } else if playing {
                    "Pause"
                } else {
                    "Play"
                },
                if playing { "pause" } else { "play" },
                true,
            ))
            .when(full, |r| {
                r.child(control(Verb::Next, "Next track", "skip-forward", false))
            })
    }

    fn popover_transport(&self, cx: &Cx) -> Div {
        let control = |verb, label, glyph, primary| {
            let c = colors();
            let hint = match verb {
                Verb::Previous => "Previous track (←)",
                Verb::Next => "Next track (→)",
                Verb::SetPlaying(true) => "Play (Space with panel focused)",
                Verb::SetPlaying(false) => "Pause (Space with panel focused)",
                _ => label,
            };
            let button = tap(cx, label, Act::Music(Control::Command(verb)))
                .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(hint).build(w, cx))
                .when(primary, |v| v.track_focus(&self.popover_toggle))
                .when(matches!(verb, Verb::Previous), |v| {
                    v.track_focus(&self.popover_previous)
                })
                .when(matches!(verb, Verb::Next), |v| {
                    v.track_focus(&self.popover_next)
                })
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(if primary { 44. } else { 36. }))
                .rounded_full()
                .when(primary, |v| {
                    v.bg(rgb(c.ink))
                        .border_1()
                        .border_color(rgb(c.ink))
                        .shadow(material::contact())
                })
                .when(!primary, |v| {
                    v.bg(material::fill(Level::Well))
                        .border_1()
                        .border_color(rgb(c.edge))
                })
                .hover(move |v| v.bg(rgb(if primary { c.accent } else { c.hover })))
                .child(icon(
                    glyph,
                    if primary { mark::MEDIUM } else { mark::SMALL },
                    if primary { c.nav } else { c.ink },
                ));
            #[cfg(feature = "visual-tests")]
            let button = if primary {
                let target = self.pause_target.clone();
                button.relative().child(
                    canvas(
                        move |bounds, w, _| {
                            let center = bounds.center();
                            target.set(w.content_mask().bounds.contains(&center).then_some(center))
                        },
                        |_, _, _, _| (),
                    )
                    .absolute()
                    .inset_0(),
                )
            } else {
                button
            };
            button
        };
        let playing = self.playback.state == State::Playing;
        row()
            .flex_none()
            .w_full()
            .justify_center()
            .gap(px(space::XS))
            .child(control(
                Verb::Previous,
                "Previous track",
                "skip-back",
                false,
            ))
            .child(control(
                Verb::SetPlaying(!playing),
                if playing { "Pause" } else { "Play" },
                if playing { "pause" } else { "play" },
                true,
            ))
            .child(control(Verb::Next, "Next track", "skip-forward", false))
    }

    fn transport_now_playing(&self, cx: &Cx, service: Service) -> Div {
        let c = colors();
        let track = &self.playback;
        let short = viewport().height < 620.;
        let very_short = viewport().height < 500.;
        let queue = self.browser.has_queue();
        let expanded = self.browser.queue_open() && queue;
        let playing = track.state == State::Playing;
        let title = if !track.title.trim().is_empty() {
            track.title.clone()
        } else if track.state == State::Idle {
            "Choose a track".into()
        } else {
            "Track title unavailable".into()
        };
        let artist = if !track.artist.trim().is_empty() {
            track.artist.clone()
        } else if track.state == State::Idle {
            format!("Start a playlist in {}", service.name())
        } else {
            service.name().into()
        };
        let header = row()
            .flex_none()
            .justify_between()
            .gap(px(space::XS))
            .child(
                tap(cx, "Choose music player", Act::Music(Control::Sources))
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap(px(space::XS))
                    .h(px(30.))
                    .rounded(px(look().corner(radius::CONTROL)))
                    .px(px(5.))
                    .hover(|v| v.bg(rgb(c.hover)))
                    .child(icon(
                        if playing { "audio-lines" } else { "headphones" },
                        mark::SMALL,
                        c.accent,
                    ))
                    .child(
                        txt(service.name(), ty::CONTROL, c.ink)
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate(),
                    )
                    .child(icon("chevron-down", mark::SMALL, c.soft)),
            )
            .child(
                row()
                    .flex_none()
                    .gap(px(6.))
                    .when(track.state == State::Paused, |v| {
                        v.child(txt("Paused", ty::META, c.soft))
                    })
                    .child(
                        playlist::small(cx, "Study playlists", "disc-3", playlist::Action::Moods)
                            .bg(material::fill(Level::Well))
                            .border_1()
                            .border_color(rgb(c.edge)),
                    )
                    .when(true, |v| {
                        #[cfg(target_os = "macos")]
                        let v = v.child(studio::expand(cx));
                        v
                    })
                    .child(self.close_button(cx)),
            );
        let timing = popover_timing(track, self.sampled.elapsed());
        let time = timing.map(|(position, duration)| {
            let elapsed = popover_clock(position);
            let left = format!("−{}", popover_clock(duration - position));
            let text = |value: String| {
                txt(value, ty::LABEL, c.soft)
                    .font_family(look().mono())
                    .line_height(px(14.))
                    .flex_none()
            };
            row()
                .flex_none()
                .w_full()
                .h(px(16.))
                .gap(px(space::XS))
                .child(text(elapsed))
                .child(
                    div()
                        .flex_1()
                        .h(px(4.))
                        .rounded_full()
                        .bg(rgb(c.edge))
                        .child(
                            div()
                                .h_full()
                                .rounded_full()
                                .bg(rgb(c.accent))
                                .w(relative(position as f32 / duration as f32)),
                        ),
                )
                .child(text(left))
        });
        let mut meta = col()
            .flex_1()
            .min_w_0()
            .gap(px(2.))
            .child(
                txt(title, ty::SMALL_TITLE, c.ink)
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(px(22.))
                    .truncate(),
            )
            .child(
                txt(artist, ty::CONTROL, c.soft)
                    .line_height(px(18.))
                    .truncate(),
            );
        if let Some(time) = time {
            meta = meta.child(time);
        }
        let side = if short { 56. } else { 72. };
        let cover = self.cover.picture.clone().unwrap_or_else(cover::record);
        let artwork = div()
            .flex_none()
            .size(px(side))
            .rounded(px(look().corner(12.)))
            .overflow_hidden()
            .bg(material::fill(Level::Well))
            .child(
                img(cover)
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .rounded(px(look().corner(12.))),
            );
        let now = row()
            .flex_none()
            .w_full()
            .items_center()
            .gap(px(space::SM))
            .child(artwork)
            .child(meta);
        let actions = row()
            .flex_none()
            .gap(px(6.))
            .child(button(
                cx,
                "View current playlist",
                "list-music",
                playlist::act(playlist::Action::Current),
                false,
            ))
            .child(div().flex_1())
            .when(queue, |v| {
                v.child(
                    chip(
                        cx,
                        "Up next",
                        expanded,
                        playlist::act(playlist::Action::Queue),
                    )
                    .aria_expanded(expanded),
                )
            })
            .when(!queue && !very_short, |v| {
                v.child(link(
                    cx,
                    "Flow State",
                    playlist::act(playlist::Action::Flow),
                ))
            });
        let mut panel = col()
            .flex_none()
            .gap(px(if short { space::XS } else { space::SM }))
            .child(header)
            .child(now)
            .child(self.popover_transport(cx))
            .child(actions);
        if expanded {
            panel = panel.child(self.browser.queue_rows(playlist::available_height() < 495.));
        }
        panel.when_some(self.browser.notice(), |v, notice| {
            v.child(txt(notice, ty::META, c.soft))
        })
    }
}

impl Hall {
    #[cfg(target_os = "macos")]
    pub(super) fn resume_music_remote(&mut self, w: &mut Window, cx: &mut Cx) {
        if self.plugins.restores_spotify() {
            // Local observation only. Library authorization waits for the panel.
            self.player.service = Some(Service::Spotify);
            self.music(Control::Command(Verb::Status), w, cx);
        }
    }

    pub fn close_player(&mut self, w: &mut Window, cx: &mut Cx) {
        self.player.open = false;
        self.player.sources = false;
        self.player.stop_transport_timer();
        self.player.cover.clear(cx);
        self.player.browser.back();
        w.focus(
            &self
                .player
                .previous
                .take()
                .unwrap_or_else(|| self.focus.clone()),
            cx,
        );
        cx.notify();
    }

    #[cfg(target_os = "macos")]
    fn start_spotify(
        &mut self,
        id: &str,
        track: bool,
        context: Option<&str>,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        let Ok(id) = <[u8; 22]>::try_from(id.as_bytes()) else {
            return;
        };
        let context = context.and_then(|s| s.as_bytes().try_into().ok());
        let p = &mut self.player;
        if !spotify_transport_available()
            || (p.service == Some(Service::Apple) && p.playback.state == State::Playing)
        {
            return;
        }
        if track && p.current_spotify_track(std::str::from_utf8(&id).unwrap_or_default()) {
            let play = p.playback.state != State::Playing;
            self.music(Control::Command(Verb::SetPlaying(play)), w, cx);
            return;
        }
        if p.service != Some(Service::Spotify) {
            if p.busy {
                return;
            }
            p.revision += 1;
            p.events = None;
            p.cover.clear(cx);
            p.browser.changed_track();
            p.playback = Playback::default();
            p.service = Some(Service::Spotify);
            if !self.plugins.remember_spotify(true) {
                p.browser.preference_error = true;
            }
        }
        p.sources = false;
        self.music(Control::Command(Verb::Start { id, track, context }), w, cx);
    }

    pub fn music(&mut self, control: Control, w: &mut Window, cx: &mut Cx) {
        if !self.plugins.music {
            return;
        }
        let p = &mut self.player;
        if p.open
            && matches!(
                control,
                Control::Sources | Control::Browse(_) | Control::Select(_) | Control::Disconnect
            )
        {
            // Keep Escape and Tab in the panel when the triggering row disappears.
            w.focus(&p.focus, cx);
        }
        let command = match control {
            Control::Panel => {
                if p.open {
                    self.close_player(w, cx);
                } else {
                    p.previous = w.focused(cx);
                    w.focus(&p.focus, cx);
                    p.open = true;
                    p.start_transport_timer(w, cx);
                    #[cfg(target_os = "macos")]
                    if p.service == Some(Service::Spotify) {
                        p.browser.restore(w, cx)
                    }
                    p.load_cover(cx);
                }
                return;
            }
            Control::Sources => {
                p.sources = !p.sources;
                p.browser.back();
                return;
            }
            Control::Select(service) => {
                if !cfg!(target_os = "macos") {
                    open_music(service.web(), cx);
                    return;
                }
                p.cover.clear(cx);
                p.sources = false;
                p.reset(Some(service), cx);
                p.browser.preference_error =
                    !self.plugins.remember_spotify(service == Service::Spotify);
                #[cfg(target_os = "macos")]
                if service == Service::Spotify {
                    p.browser.restore(w, cx)
                }
                Verb::Status
            }
            Control::Disconnect => {
                p.cover.clear(cx);
                p.sources = false;
                p.reset(None, cx);
                p.browser.preference_error = !self.plugins.remember_spotify(false);
                return;
            }
            Control::Browse(playlist::Action::Back) => {
                p.back_to_music();
                return;
            }
            Control::Browse(a) => {
                self.browse(a, w, cx);
                return;
            }
            Control::Download => {
                cx.open_url("https://www.spotify.com/download/mac/");
                return;
            }
            Control::Command(command) => command,
        };
        let Some(service) = p.service else { return };
        if let Verb::SetPlaying(play) = command {
            p.playback.reflect(play, p.sampled.elapsed());
            p.sampled = Instant::now();
            cx.notify();
        }
        if p.busy {
            if matches!(command, Verb::SetPlaying(_))
                && matches!(p.commands.back(), Some(Verb::SetPlaying(_)))
            {
                p.commands.pop_back();
            }
            p.commands.push_back(command);
            return;
        }
        #[cfg(target_os = "macos")]
        let signal = p
            .events
            .get_or_insert_with(|| events::Events::new(service))
            .signal
            .clone();
        p.start_notice = None;
        #[cfg(target_os = "macos")]
        if matches!(command, Verb::Start { .. }) {
            p.start_notice = Some("Starting playback on this Mac…");
            cx.notify();
        }
        p.revision += 1;
        p.busy = true;
        let revision = p.revision;
        // Each explicit action supersedes the previous poll loop. Ignore results
        // arriving after switching clients, disconnecting or closing the window.
        cx.spawn_in(w, async move |this, cx| {
            let mut verb = command;
            loop {
                #[cfg(target_os = "macos")]
                let grant = if matches!(verb, Verb::Start { .. }) {
                    this.update(cx, |s, _| s.player.browser.grant.clone())
                        .ok()
                        .flatten()
                } else {
                    None
                };
                let (playback, notice) = cx
                    .background_executor()
                    .spawn(async move {
                        #[cfg(target_os = "macos")]
                        if let Verb::Start { id, track, context } = verb {
                            #[cfg(feature = "visual-tests")]
                            if std::env::var_os("HALL_PASS_SMOKE").is_some() {
                                return (send(service, verb), None);
                            }
                            let before = send(service, Verb::Status);
                            if !before.ready() {
                                return (before, None);
                            }
                            let Some(grant) = grant else {
                                return (before, Some("Sign in to Spotify to start a track."));
                            };
                            let result = grant.start_track(
                                &String::from_utf8_lossy(&id),
                                track,
                                context
                                    .as_ref()
                                    .map(|v| String::from_utf8_lossy(v))
                                    .as_deref(),
                            );
                            if let Err(message) = result {
                                return (before, Some(message));
                            }
                            // Acknowledgement precedes the desktop metadata change.
                            std::thread::sleep(Duration::from_millis(180));
                        }
                        (send(service, verb), None::<&'static str>)
                    })
                    .await;
                #[cfg(feature = "visual-tests")]
                let mut playback = playback;
                let playback_closed = playback.state == State::Closed;
                let poll = !matches!(playback.state, State::Missing | State::Denied);
                let mut queued = None;
                let fast = verb != Verb::Status || playback.state == State::Opening;
                let applied = this.update(cx, |s, cx| {
                    let p = &mut s.player;
                    if p.revision != revision {
                        return false;
                    }
                    #[cfg(target_os = "macos")]
                    if let Verb::Start { id, track, context } = verb
                        && notice.is_none()
                        && playback.ready()
                    {
                        p.selected = context.filter(|_| track).map(|list| {
                            (
                                String::from_utf8_lossy(&id).into_owned(),
                                String::from_utf8_lossy(&list).into_owned(),
                            )
                        });
                    }
                    #[cfg(feature = "visual-tests")]
                    if std::env::var_os("HALL_PASS_SMOKE").is_some()
                        && matches!(verb, Verb::SetPlaying(_) | Verb::Status)
                    {
                        playback.id = p.playback.id.clone();
                        if !p.playback.title.is_empty() {
                            playback.title = p.playback.title.clone();
                        }
                        if verb == Verb::Status && p.ready() {
                            return true;
                        }
                    }
                    queued = p.commands.pop_front();
                    if queued.is_some() {
                        return true;
                    }
                    p.busy = false;
                    if verb != Verb::Status || !playback.ready() {
                        p.start_notice = notice;
                    }
                    #[cfg(target_os = "macos")]
                    if verb == Verb::Status
                        && p.selected
                            .as_ref()
                            .is_some_and(|(id, _)| !playback.id.ends_with(id))
                    {
                        p.selected = None;
                    }
                    let changed = !p.playback.same_track(&playback);
                    let redraw = p.open || changed || p.playback.state != playback.state;
                    // Some clients return the previous state while processing the Apple Event.
                    if let Verb::SetPlaying(play) = verb
                        && playback.ready()
                        && play != (playback.state == State::Playing)
                    {
                        return true;
                    }
                    if changed || !playback.ready() {
                        p.browser.changed_track();
                    }
                    if changed || !playback.ready() || p.playback.artwork != playback.artwork {
                        p.cover.clear(cx);
                    }
                    p.playback = playback;
                    p.sampled = Instant::now();
                    p.load_cover(cx);
                    #[cfg(target_os = "macos")]
                    if changed {
                        p.refresh_queue(cx);
                    }
                    if redraw {
                        cx.notify()
                    }
                    true
                });
                if let Some(next) = queued {
                    verb = next;
                    continue;
                }
                if !poll || !matches!(applied, Ok(true)) {
                    break;
                }
                verb = Verb::Status;
                // Notifications only wake the reader. Never trust their track data.
                let since = Instant::now();
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(110))
                        .await;
                    #[cfg(target_os = "macos")]
                    let changed = signal.swap(false, std::sync::atomic::Ordering::AcqRel);
                    #[cfg(not(target_os = "macos"))]
                    let changed = false;
                    let Ok(Some(open)) = this.update(cx, |s, _| {
                        (s.player.revision == revision).then_some(s.player.open)
                    }) else {
                        return;
                    };
                    let Ok(visible) = cx.update(|w, _| w.is_visible()) else {
                        return;
                    };
                    let interval = if playback_closed {
                        8000
                    } else if fast {
                        230
                    } else if !visible {
                        8000
                    } else if open {
                        950
                    } else {
                        1900
                    };
                    if changed || since.elapsed() >= Duration::from_millis(interval) {
                        break;
                    }
                }
            }
        })
        .detach();
    }

    pub fn player_panel(&self, _w: &Window, cx: &Cx) -> impl IntoElement + use<> {
        let p = &self.player;
        let c = colors();
        let view = viewport();
        let compact = view.height < 760.;
        let anchor = if view.width < 740. {
            space::SM
        } else {
            space::LG
        };
        let safe_width = (view.width - 2. * anchor).max(0.);
        #[cfg(target_os = "macos")]
        let studio = matches!(p.browser.view, playlist::View::Studio);
        #[cfg(not(target_os = "macos"))]
        let studio = false;
        let transport_width = 312.;
        let desired_width = if p.ready() && !p.sources && !p.browser.visible() {
            transport_width
        } else if studio {
            818.
        } else {
            playlist::WIDTH
        };
        let panel_width = desired_width.min(safe_width);
        let height_fraction = if view.height < 500. {
            0.68
        } else if compact {
            0.56
        } else {
            0.44
        };
        let max_height = (view.height * height_fraction).min(playlist::available_height());
        let choose = |service: Service| {
            let selected = p.service == Some(service);
            chip(
                cx,
                service.name(),
                selected,
                Act::Music(Control::Select(service)),
            )
            .aria_selected(selected)
        };
        let mut panel = material::surface(col(), Level::Floating)
            .id("music-panel")
            .occlude()
            .tab_group()
            .track_focus(&p.focus)
            .role(Role::Group)
            .aria_label("Study music")
            .when(p.ready() && !p.browser_visible(), |v| {
                v.capture_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                    let panel_focused = s.player.focus.is_focused(w);
                    if let Some(verb) = transport_shortcut(
                        e.keystroke.key.as_str(),
                        e.keystroke.modifiers,
                        panel_focused,
                        s.player.playback.state == State::Playing,
                    ) {
                        w.prevent_default();
                        cx.stop_propagation();
                        if !e.is_held {
                            s.act(Act::Music(Control::Command(verb)), w, cx);
                        }
                    } else if e.keystroke.key == "tab"
                        && !e.keystroke.modifiers.shift
                        && panel_focused
                    {
                        let next = s.player.popover_previous.clone();
                        w.focus(&next, cx);
                        w.prevent_default();
                        cx.stop_propagation();
                    }
                }))
            })
            .absolute()
            .bottom(px(layout::STUDY_BAR + space::XS))
            .left(px(anchor))
            .rounded(px(look().corner(18.)))
            .p(px(space::SM))
            .gap(px(if compact { space::XS } else { space::SM }))
            .w(px(panel_width))
            .max_h(px(max_height))
            .overflow_y_scroll()
            .on_mouse_down_out(cx.listener(|s, e: &MouseDownEvent, w, cx| {
                if e.position.y < px(viewport().height - layout::STUDY_BAR) {
                    s.close_player(w, cx)
                }
            }));
        #[cfg(target_os = "macos")]
        if matches!(p.browser.view, playlist::View::Studio) {
            return panel.child(p.studio_panel(cx));
        }
        if p.browser.visible() {
            return panel.child(p.playlist_panel(cx, max_height));
        }
        if let Some(service) = p.service
            && p.ready()
            && !p.sources
        {
            return panel.child(p.transport_now_playing(cx, service));
        }
        panel = panel
            .child(
                row()
                    .flex_none()
                    .justify_between()
                    .gap(px(space::XS))
                    .when(p.ready(), |row| {
                        row.child(playlist::small(
                            cx,
                            "Back to player",
                            "arrow-left",
                            playlist::Action::Back,
                        ))
                    })
                    .child(title("Study music", ty::ROW_TITLE))
                    .child(div().flex_1())
                    .when(!compact, |v| {
                        #[cfg(target_os = "macos")]
                        let v = v.child(link(
                            cx,
                            "Spotify library",
                            Act::Music(Control::Browse(playlist::Action::Studio(
                                studio::Command::Open,
                            ))),
                        ));
                        v
                    })
                    .child(p.close_button(cx)),
            )
            .child(
                row()
                    .gap(px(space::XS))
                    .flex_none()
                    .child(choose(Service::Spotify))
                    .child(choose(Service::Apple)),
            );
        if let Some(service) = p.service {
            let name = service.name();
            let help = match p.playback.state {
                State::Missing if service == Service::Spotify => {
                    "Install Spotify for Mac, then choose Spotify here again.".into()
                }
                State::Missing => "Apple Music isn’t available on this Mac.".into(),
                State::Closed => format!("{name} is closed. You can still browse playlists."),
                State::Denied => format!(
                    "Allow Hall Pass to control {name} in System Settings → Privacy & Security → Automation. Then choose {name} again."
                ),
                State::Error => format!(
                    "Check that {name} is open and signed in, then select it above to retry."
                ),
                State::Opening => "Connecting to the player…".into(),
                State::Idle => format!("Choose a song or playlist in {name} to start."),
                _ => p.playback.label(service),
            };
            panel = panel
                .child(rule())
                .child(
                    txt(help, ty::CONTROL, c.ink)
                        .flex_none()
                        .when(p.ready(), |v| v.truncate()),
                )
                .child(
                    row()
                        .flex_none()
                        .gap(px(space::XS))
                        .when(
                            p.playback.state == State::Missing && service == Service::Spotify,
                            |r| {
                                r.child(button(
                                    cx,
                                    "Get Spotify",
                                    "external-link",
                                    Act::Music(Control::Download),
                                    false,
                                ))
                            },
                        )
                        .when(p.playback.state == State::Closed, |r| {
                            r.child(button(
                                cx,
                                "Start in background",
                                "headphones",
                                Act::Music(Control::Command(Verb::LaunchBackground)),
                                false,
                            ))
                        })
                        .child(link(
                            cx,
                            "Disconnect player",
                            Act::Music(Control::Disconnect),
                        )),
                );
        } else {
            panel = panel.child(txt(if cfg!(target_os="macos") {
                "Choose a player to control what’s already playing on this Mac."
            } else if cfg!(target_os = "ios") {
                "Choose a player to open its app or website. Use Control Center for playback."
            } else {"Choose a web player to open in your browser. Playback controls are available on Mac."},ty::CONTROL,c.soft).flex_none());
        }
        if let Some(notice) = p.browser.notice() {
            panel = panel.child(txt(notice, ty::META, c.soft))
        }
        if compact && cfg!(target_os = "ios") {
            panel.child(row().child(link(
                cx,
                "Study playlists",
                Act::Music(Control::Browse(playlist::Action::Moods)),
            )))
        } else if compact {
            panel
        } else {
            panel.child(p.recommendation(cx))
        }
    }

    pub fn study_bar(&self, w: &Window, cx: &Cx) -> Div {
        let p = &self.player;
        let width = viewport().width;
        let c = colors();
        let reward = self
            .celebration
            .as_ref()
            .and_then(|event| event.display(w, self.p.reduce_motion || cx.reduce_motion()));
        let touch = cfg!(target_os = "ios");
        let keyboard = touch && w.insets().ime.bottom > px(0.);
        let narrow = width < 740. && reward.is_some();
        let full = p.ready() && width >= 860.;
        let label = p
            .service
            .map_or_else(|| "Study music".to_owned(), |s| p.playback.label(s));
        let player = row()
            .gap(px(space::XS))
            .min_w_0()
            .flex_1()
            .child(p.transport(cx, full))
            .child(
                tap(
                    cx,
                    format!("Music controls · {label}"),
                    Act::Music(Control::Panel),
                )
                .aria_expanded(p.open)
                .flex()
                .min_w_0()
                .h(px(32.))
                .items_center()
                .gap(px(space::XS))
                .rounded(px(look().corner(radius::CONTROL)))
                .px(px(space::XS))
                .hover(|v| v.bg(rgb(c.hover)))
                .when(!narrow, |v| {
                    v.child(icon(
                        if p.playback.state == State::Playing {
                            "audio-lines"
                        } else {
                            "headphones"
                        },
                        mark::SMALL,
                        c.soft,
                    ))
                    .child(txt(label, ty::META, c.ink).min_w_0().truncate())
                })
                .child(icon(
                    if p.open { "chevron-down" } else { "chevron-up" },
                    mark::SMALL,
                    c.soft,
                )),
            );
        // Desktop rewards include their own guide margin. The touch bar
        // reserves a slot even when it shows a reward or keyboard control.
        let reserve =
            if self.settings.a.wisp && self.page != Page::Guide && (touch || reward.is_none()) {
                wisp::footer_reserve(width)
            } else {
                0.
            };
        let width = width - reserve;
        let bar = desk::study_bar_frame(reserve);
        let bar = if touch {
            let leading = row().flex_1().min_w_0();
            // In short landscape the floating conversation provides its own
            // accessible Done button. Keep the footer slot clear underneath.
            let leading = if keyboard
                && viewport().editing_landscape()
                && self.page != Page::Guide
                && self.chat.composer.read(cx).focus_handle(cx).is_focused(w)
            {
                leading
            } else if keyboard {
                leading.child(
                    interactive("hide-keyboard", "Hide keyboard")
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(px(layout::STUDY_BAR))
                        .min_w(px(60.))
                        .child(txt("Done", ty::CONTROL, c.accent).font_weight(FontWeight::SEMIBOLD))
                        .on_click(cx.listener(|s, _, w, cx| {
                            w.focus(&s.focus, cx);
                            w.dismiss_virtual_keyboard();
                        })),
                )
            } else if self.plugins.music {
                leading.child(
                    tap(cx, "Study music", Act::Music(Control::Panel))
                        .aria_expanded(p.open)
                        .flex()
                        .items_center()
                        .gap(px(space::XXS))
                        .h(px(layout::STUDY_BAR))
                        .min_w(px(44.))
                        .child(icon("headphones", mark::MEDIUM, c.soft))
                        .child(txt("Music", ty::CONTROL, c.ink)),
                )
            } else {
                leading
            };
            bar.child(leading)
        } else {
            bar.when(self.plugins.music, |v| v.child(player))
                .when(!self.plugins.music && reward.is_none(), |v| {
                    v.child(div().flex_1())
                })
        };
        if let Some(reward) = reward {
            return bar.child(reward.when(touch, |v| {
                v.mr_0().when(width >= 740., |v| v.max_w(px(width * 0.5)))
            }));
        }
        let date = today();
        let metrics_width = if touch {
            width * 0.52
        } else if self.plugins.music {
            (width - if p.ready() { 310. } else { 160. }).max(180.)
        } else {
            width
        };
        let mut lessons_today = 0;
        let mut xp_today = 0;
        for (id, day) in &self.p.completed {
            if *day == date {
                lessons_today += 1;
                xp_today += self.p.points.get(id).copied().unwrap_or(0) as usize;
            }
        }
        bar.child(desk::study_metrics(
            cx,
            desk::StudyMetrics {
                stars: self.p.daily_stars(date),
                streak: self.p.streak(date),
                xp: self.p.xp(),
                lessons_today,
                xp_today,
            },
            metrics_width,
        ))
    }
}
#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::{Playback, Service, State};
    use std::process::Command;

    #[test]
    fn transport_shortcuts_preserve_button_activation_and_modified_keys() {
        use super::{Modifiers, Verb, transport_shortcut};
        let plain = Modifiers::default();
        assert!(transport_shortcut("left", plain, true, false) == Some(Verb::Previous));
        assert!(transport_shortcut("right", plain, false, true) == Some(Verb::Next));
        for playing in [true, false] {
            assert!(
                transport_shortcut("space", plain, true, playing)
                    == Some(Verb::SetPlaying(!playing))
            );
            assert!(transport_shortcut("space", plain, false, playing).is_none());
        }
        let shifted = Modifiers {
            shift: true,
            ..plain
        };
        assert!(transport_shortcut("left", shifted, true, false).is_none());
        assert!(transport_shortcut("tab", plain, true, false).is_none());
    }

    #[test]
    fn closed_spotify_stays_closed_until_explicit_launch() {
        let js=[ "(function(){",include_str!("player.js"),r#"
        const ObjC={import(){},unwrap(v){return v}};
        const $={NSWorkspace:{sharedWorkspace:{URLForApplicationWithBundleIdentifier(){return {path:"installed"}}}},NSRunningApplication:{runningApplicationsWithBundleIdentifier(){return {count:0}}}};
        function Application(){throw Error("Application launched unexpectedly")}
        return JSON.stringify(["connect","status","play","pause","start","previous","next"].map(v=>JSON.parse(run(["com.spotify.client",v])).state));
        })()"#].join("
");
        let out = Command::new("/usr/bin/osascript")
            .args(["-l", "JavaScript", "-e", &js])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            serde_json::from_slice::<Vec<String>>(&out.stdout).unwrap(),
            vec!["closed"; 7]
        );
    }

    #[test]
    fn native_bridge_uses_only_the_requested_transport_command() {
        // Execute the actual JXA dispatch function against a local test double.
        // Do not activate a client or request macOS Automation in a test.
        let js = ["(function(){",include_str!("player.js"),r#"
            let track = 1, playing = false;
            const client = {
                playerState() { return playing ? "playing" : "paused"; },
                play(){playing=true;}, pause(){playing=false;},
                nextTrack() {track++;},
                previousTrack() {track--;},
                currentTrack: {name(){return "Track "+track;},artist(){return "Artist";}}
            };
            return JSON.stringify(["status","play","next","previous","pause","pause","play","play"].map(v=>readPlayer(client,v)));
        })()"#].join("\n");
        let result = Command::new("/usr/bin/osascript")
            .args(["-l", "JavaScript", "-e", &js])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let reports: Vec<Playback> = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(reports[0].state, State::Paused);
        assert_eq!(reports[1].state, State::Playing);
        assert_eq!(reports[2].label(Service::Apple), "Track 2  ·  Artist");
        assert_eq!(reports[3].label(Service::Spotify), "Track 1  ·  Artist");
        assert_eq!(reports[0], reports[4]);
        assert_eq!(reports[4], reports[5]);
        assert_eq!(reports[6], reports[7]);
    }

    #[test]
    fn optional_metadata_and_apple_playlist_paging() {
        let js = [
            "(function(){",
            include_str!("player.js"),
            r#"
            const tracks = Array.from({length: 23}, (_, i) => ({
                name() {return "Song " + i;}, artist() {return "Artist";},
                persistentID() {return "id" + i;}
            }));
            const song = tracks[21];
            const client = {
                playerState() {return "playing";},
                playerPosition() {return 76.25;},
                currentTrack: song,
                currentPlaylist: {name() {return "Study";}, tracks}
            };
            const missing = readPlayer(client,"status",true);
            song.duration = () => 205;
            const apple = readPlayer(client,"status",false);
            song.duration = () => 205000;
            song.artworkUrl = () => "https://i.scdn.co/image/example";
            const spotify = readPlayer(client,"status",true);
            return JSON.stringify([missing, apple, spotify, playlistPage(client, 20)]);
        })()"#,
        ]
        .join("\n");
        let output = Command::new("/usr/bin/osascript")
            .args(["-l", "JavaScript", "-e", &js])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let (missing, apple, spotify, page): (Playback, Playback, Playback, serde_json::Value) =
            serde_json::from_slice(&output.stdout).unwrap();
        assert!(missing.ready() && missing.duration.is_none() && missing.artwork.is_empty());
        assert_eq!(
            (apple.position, apple.duration),
            (Some(76250), Some(205000))
        );
        assert_eq!(spotify.duration, apple.duration);
        assert_eq!(spotify.artwork, "https://i.scdn.co/image/example");
        assert_eq!(page["rows"].as_array().unwrap().len(), 3);
        assert_eq!(page["rows"][1]["current"], true);
        assert_eq!(page["offset"], 20);
    }

    #[test]
    fn only_available_clients_offer_transport() {
        for state in [
            "missing", "opening", "closed", "denied", "error", "idle", "playing", "paused",
        ] {
            let response: Playback =
                serde_json::from_value(serde_json::json!({"state":state})).unwrap();
            assert_eq!(
                response.ready(),
                matches!(state, "idle" | "playing" | "paused")
            );
        }
    }
}
