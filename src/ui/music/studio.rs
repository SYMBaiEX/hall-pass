use super::*;
use playlist::{Action, View, act};
use spotify::{Item, Reply, Request};

#[derive(Clone, Copy)]
pub enum Command {
    Open,
    Login,
    Library,
    Search,
    New,
    Submit,
    Next,
    Previous,
    Browse(usize),
    Play(usize),
    Add(usize),
    Copy(usize),
    Logout,
}
#[derive(Default, PartialEq, Clone, Copy)]
enum Tab {
    #[default]
    Picks,
    Library,
    Search,
    New,
}

#[derive(Default)]
pub(super) struct Studio {
    input: Option<Entity<InputState>>,
    tab: Tab,
    items: Vec<Item>,
    art: Vec<Option<Arc<RenderImage>>>,
    offset: usize,
    next: bool,
    query: String,
    target: Option<Item>,
    status: Option<&'static str>,
    busy: bool,
    generation: u64,
    cancel: Option<Arc<std::sync::atomic::AtomicBool>>,
}

fn action(cmd: Command) -> Act {
    act(Action::Studio(cmd))
}
impl Studio {
    pub fn clear_images(&mut self, cx: &mut Cx) {
        for image in self.art.drain(..).flatten() {
            cx.drop_image(image, None)
        }
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
        self.generation = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) as u64;
    }
    fn rows(&mut self, items: Vec<Item>, cx: &mut Cx) {
        self.clear_images(cx);
        self.items = items;
        self.art = vec![None; self.items.len()];
        if offline() {
            return;
        }
        let generation = self.generation;
        let picks = self.tab == Tab::Picks;
        let urls = self
            .items
            .iter()
            .map(|i| (i.art.clone(), i.id.clone()))
            .collect::<Vec<_>>();
        cx.spawn(async move |this, cx| {
            for (i, (url, id)) in urls.into_iter().enumerate() {
                if this
                    .update(cx, |s, _| {
                        s.player.open && s.player.studio.generation == generation
                    })
                    .ok()
                    != Some(true)
                {
                    break;
                }
                let img = cx
                    .background_executor()
                    .spawn(async move {
                        let url = if picks { moods::metadata(&id)?.1 } else { url };
                        cover::load(Service::Spotify, &url, "").and_then(|b| cover::decode(&b))
                    })
                    .await;
                if this
                    .update(cx, |s, cx| {
                        let studio = &mut s.player.studio;
                        if studio.generation != generation {
                            return false;
                        }
                        studio.art[i] = img;
                        cx.notify();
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
}
impl Drop for Studio {
    fn drop(&mut self) {
        if let Some(flag) = &self.cancel {
            flag.store(true, std::sync::atomic::Ordering::Relaxed)
        }
    }
}
impl Hall {
    pub(super) fn studio_command(&mut self, cmd: Command, w: &mut Window, cx: &mut Cx) {
        use Command::*;
        let p = &mut self.player;
        let b = &mut p.browser;
        let studio = &mut p.studio;
        let grant = b.grant.clone().filter(|g| g.current());
        if matches!(cmd, Logout) {
            b.reset();
            b.forget(cx);
            studio.clear_images(cx);
            *studio = Studio::default();
            return;
        }
        b.view = View::Studio;
        if studio.busy {
            return;
        }
        studio.status = None;
        let input = studio
            .input
            .get_or_insert_with(|| {
                cx.new(|cx| InputState::new(w, cx).placeholder("Search Spotify tracks"))
            })
            .clone();

        let req = match cmd {
            Open => {
                b.restore(w, cx);
                studio.tab = Tab::Picks;
                studio.next = false;
                studio.offset = 0;
                let shelf = moods::Shelf::load();
                let items = (0..28)
                    .filter_map(|i| shelf.item(i))
                    .map(|(id, name, detail)| Item {
                        id: id.into(),
                        name: name.into(),
                        detail: detail.into(),
                        art: String::new(),
                        track: false,
                    })
                    .collect();
                studio.rows(items, cx);
                return;
            }
            Browse(i) => {
                if offline() {
                    studio.status = Some("Spotify needs an internet connection.");
                    return;
                }
                if let Some(item) = studio.items.get(i) {
                    b.from_studio = true;
                    b.open_tracks(item.id.clone(), item.name.clone(), 0, false, w, cx);
                }
                return;
            }
            Copy(i) => {
                if let Some(item) = studio.items.get(i) {
                    let kind = if item.track { "track" } else { "playlist" };
                    cx.write_to_clipboard(ClipboardItem::new_string(format!(
                        "https://open.spotify.com/{kind}/{}",
                        item.id
                    )));
                    studio.status = Some("Spotify link copied.")
                }
                return;
            }
            Login => {
                b.login(w, cx);
                return;
            }
            Library => Request::Library(0),
            Search | New => {
                studio.tab = if matches!(cmd, Search) {
                    Tab::Search
                } else {
                    Tab::New
                };
                studio.next = false;
                studio.offset = 0;
                studio.rows(vec![], cx);
                let hint = if studio.tab == Tab::Search {
                    "Search songs or artists"
                } else {
                    "Playlist name"
                };
                let field = cx.new(|cx| InputState::new(w, cx).placeholder(hint));
                if studio.tab == Tab::Search {
                    cx.subscribe_in(&field, w, |s, _, ev: &InputEvent, w, cx| {
                        if matches!(ev, InputEvent::PressEnter { .. })
                            && s.player.open
                            && matches!(s.player.browser.view, View::Studio)
                            && s.player.studio.tab == Tab::Search
                        {
                            s.act(action(Submit), w, cx);
                        }
                    })
                    .detach();
                }
                field.update(cx, |s, cx| s.focus(w, cx));
                studio.input = Some(field);
                return;
            }
            Submit => {
                let q = input.read(cx).value().trim().to_owned();
                if q.is_empty() || q.chars().count() > 100 {
                    studio.status = Some("Enter between 1 and 100 characters.");
                    return;
                }
                if studio.tab == Tab::New {
                    Request::Create(q)
                } else {
                    Request::Search(q, 0)
                }
            }
            Next | Previous => {
                let n = if matches!(cmd, Next) {
                    studio.offset + 10
                } else {
                    studio.offset.saturating_sub(10)
                };
                if studio.tab == Tab::Library {
                    Request::Library(n)
                } else {
                    Request::Search(studio.query.clone(), n)
                }
            }
            Play(i) | Add(i) => {
                let Some(item) = studio.items.get(i) else {
                    return;
                };
                if matches!(cmd, Play(_)) {
                    let item = item.clone();
                    self.start_spotify(&item.id, item.track, None, w, cx);
                    return;
                } else if let Some(target) = &studio.target {
                    Request::Append(target.id.clone(), item.id.clone())
                } else {
                    return;
                }
            }
            Logout => return,
        };

        let page = match &req {
            Request::Library(n) => Some((Tab::Library, *n, String::new())),
            Request::Search(q, n) => Some((Tab::Search, *n, q.clone())),
            _ => None,
        };
        studio.busy = true;
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        studio.cancel = Some(cancel.clone());
        let current = cancel.clone();
        cx.spawn_in(w, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { grant.ok_or("Sign in to Spotify first.")?.request(req) })
                .await;
            let _ = this.update(cx, |s, cx| {
                let studio = &mut s.player.studio;
                if !studio.busy
                    || !studio
                        .cancel
                        .as_ref()
                        .is_some_and(|flag| Arc::ptr_eq(flag, &current))
                {
                    return;
                }
                studio.busy = false;
                studio.cancel = None;
                match result {
                    Ok(Reply::Page(items, next)) => {
                        if let Some((tab, offset, q)) = page {
                            studio.tab = tab;
                            studio.offset = offset;
                            studio.query = q;
                        }
                        studio.next = next;
                        if items.is_empty() {
                            studio.status = Some("No matches found.")
                        }
                        studio.rows(items, cx)
                    }
                    Ok(Reply::Message(t)) | Err(t) => studio.status = Some(t),
                    Ok(Reply::Created(item)) => {
                        studio.target = Some(item.clone());
                        studio.tab = Tab::Library;
                        studio.next = false;
                        studio.offset = 0;
                        studio.status = Some("Private playlist created. Search for tracks to add.");
                        studio.rows(vec![item], cx)
                    }
                }

                cx.notify()
            });
        })
        .detach()
    }
}

fn tool(cx: &Cx, label: &'static str, glyph: &'static str, cmd: Command) -> Stateful<Div> {
    playlist::small(cx, label, glyph, Action::Studio(cmd))
        .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(label).build(w, cx))
}
pub fn expand(cx: &Cx) -> Stateful<Div> {
    tool(cx, "Open music library", "expand", Command::Open)
}

fn active_track_status(current: bool, state: &State) -> Option<&'static str> {
    match (current, state) {
        (true, State::Playing) => Some("Now playing"),
        (true, State::Paused) => Some("Paused"),
        _ => None,
    }
}

impl Player {
    #[cfg(feature = "visual-tests")]
    pub fn sample_studio_tracks(&mut self, scenario: &str, cx: &mut Cx) -> Option<&'static str> {
        assert!(offline() && home().join(".test-profile").is_file());
        self.browser.view = View::Studio;
        self.studio.tab = Tab::Search;
        self.studio.rows(
            [
                "The courtyard beneath a long winter evening sky",
                "Evening light",
                "Rain on the glass",
            ]
            .into_iter()
            .enumerate()
            .map(|(i, name)| Item {
                id: format!("{i:022}"),
                name: name.into(),
                detail: "Hall Pass synthetic study session".into(),
                art: String::new(),
                track: true,
            })
            .collect(),
            cx,
        );
        let (service, state, index) = match scenario {
            "playing" => (Service::Spotify, State::Playing, 0),
            "paused" => (Service::Spotify, State::Paused, 0),
            "idle" => (Service::Spotify, State::Idle, 0),
            "error" => (Service::Spotify, State::Error, 0),
            "other-provider" => (Service::Apple, State::Playing, 0),
            "different-track" => (Service::Spotify, State::Playing, 99),
            _ => panic!("Unknown synthetic Studio playback scenario: {scenario}"),
        };
        self.service = Some(service);
        self.playback = Playback {
            state,
            id: format!("{index:022}"),
            title: "Synthetic study music".into(),
            ..Playback::default()
        };
        let item = &self.studio.items[0];
        active_track_status(
            item.track && self.current_spotify_track(&item.id),
            &self.playback.state,
        )
    }

    pub fn studio_panel(&self, cx: &Cx) -> Div {
        use Command::*;
        let s = &self.studio;
        let c = colors();
        let connected = self.browser.grant.as_ref().is_some_and(|g| g.current());
        let wide = viewport().width >= 760. && playlist::available_height() >= 385.;
        let mut body = col().gap(px(10.)).flex_none();
        if connected {
            #[cfg(target_os = "macos")]
            let tabs = mac::kit::segments(
                cx,
                "music-studio-tabs",
                [
                    ("Study", Tab::Picks, Open),
                    ("Library", Tab::Library, Library),
                    ("Search", Tab::Search, Search),
                    ("New playlist", Tab::New, New),
                ]
                .into_iter()
                .map(|(label, tab, command)| {
                    (
                        label,
                        format!("Music, {label}"),
                        s.tab == tab,
                        action(command),
                    )
                })
                .collect(),
            );
            #[cfg(target_os = "macos")]
            {
                body = body.child(tabs);
            }
            #[cfg(not(target_os = "macos"))]
            {
                body = body.child(
                    row().gap(px(6.)).flex_wrap().children(
                        [
                            ("Study", Tab::Picks, Open),
                            ("Library", Tab::Library, Library),
                            ("Search", Tab::Search, Search),
                            ("New playlist", Tab::New, New),
                        ]
                        .map(|(label, tab, cmd)| chip(cx, label, s.tab == tab, action(cmd))),
                    ),
                );
            }
        } else if self.browser.signing_in.is_some() {
            body = body.child(txt(self.browser.connecting_message(), ty::CONTROL, c.soft))
        } else if !offline() && spotify::client_id().is_some() {
            body = body.child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(button(
                        cx,
                        "Sign in with Spotify",
                        "music",
                        action(Login),
                        false,
                    ))
                    .child(txt(
                        "Library and search · Premium for playback",
                        ty::META,
                        c.soft,
                    )),
            )
        } else {
            body = body.child(txt(
                if offline() {
                    "Spotify is offline."
                } else {
                    "Study picks · Listen with Spotify for Mac."
                },
                ty::CONTROL,
                c.soft,
            ))
        }
        if connected && matches!(s.tab, Tab::Search | Tab::New) {
            let new = s.tab == Tab::New;
            if let Some(input) = &s.input {
                body = body.child(
                    row()
                        .gap(px(7.))
                        .child(div().min_w_0().flex_1().child(
                            Input::new(input).cleanable(true).aria_label(if new {
                                "Playlist name"
                            } else {
                                "Search Spotify"
                            }),
                        ))
                        .child(button(
                            cx,
                            if new { "Create private" } else { "Search" },
                            if new { "plus" } else { "search" },
                            action(Submit),
                            false,
                        )),
                );
            }
            if new {
                body = body.child(txt(
                    "Create a private playlist in Spotify, then search for tracks to add.",
                    ty::META,
                    c.soft,
                ));
            }
            if !new && let Some(target) = &s.target {
                body = body.child(
                    txt(format!("Add tracks to {}", target.name), ty::META, c.soft).truncate(),
                );
            }
        }
        if self.service == Some(Service::Spotify) && self.playback.state == State::Closed {
            body = body.child(row().child(button(
                cx,
                "Start in background",
                "headphones",
                act(Action::StartBackground),
                false,
            )));
        }
        if let Some(message) = self.transport_notice() {
            body = body.child(txt(message, ty::CONTROL, c.soft))
        }
        if let Some(t) = if s.busy {
            Some("Waiting for Spotify…")
        } else {
            self.browser.notice().or(s.status)
        } {
            body = body.child(
                txt(t, ty::CONTROL, c.accent)
                    .id("spotify-status")
                    .role(Role::Status),
            )
        }
        let mut list = col().w_full().gap(px(6.)).flex_none();
        for (i, item) in s.items.iter().enumerate() {
            let current = item.track && self.current_spotify_track(&item.id);
            let active = active_track_status(current, &self.playback.state);
            let playing = current && self.playback.state == State::Playing;
            let mut r = material::surface(
                row(),
                if active.is_some() || (i == 0 && s.tab == Tab::Picks) {
                    Level::Selected
                } else {
                    Level::Tile
                },
            )
            .w_full()
            .gap(px(8.))
            .rounded(px(look().corner(12.)))
            .px(px(7.))
            .py(px(5.))
            .flex_none();
            if let Some(Some(pic)) = s.art.get(i) {
                r = r.child(img(pic.clone()).size(px(42.)).rounded(px(6.)))
            } else {
                r = r.child(moods::sleeve(if s.tab == Tab::Picks { i } else { 4 }))
            }
            let detail = match active {
                Some(status) if !item.detail.is_empty() => format!("{status} · {}", item.detail),
                Some(status) => status.to_owned(),
                None => item.detail.to_string(),
            };
            let playback_action = if playing { "Pause" } else { "Play" };
            let item_description = if detail.is_empty() {
                item.name.clone()
            } else {
                format!("{} · {detail}", item.name)
            };
            let text = col()
                .min_w_0()
                .flex_1()
                .child(
                    txt(
                        item.name.clone(),
                        ty::CONTROL,
                        if active.is_some() { c.accent } else { c.ink },
                    )
                    .font_weight(FontWeight::SEMIBOLD)
                    .truncate(),
                )
                .child(txt(detail, ty::META, c.soft).truncate());
            if item.track && !self.can_start_spotify() {
                r = r.child(text);
            } else {
                r = r.child(
                    tap(
                        cx,
                        format!(
                            "{} {item_description}",
                            if item.track {
                                playback_action
                            } else {
                                "Browse"
                            }
                        ),
                        action(if item.track { Play(i) } else { Browse(i) }),
                    )
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .rounded(px(6.))
                    .hover(|v| v.bg(rgb(c.hover)))
                    .child(text),
                );
            }
            if self.can_start_spotify() {
                r = r.child(
                    tool(
                        cx,
                        if playing {
                            "Pause in Spotify"
                        } else {
                            "Play in Spotify"
                        },
                        if playing { "pause" } else { "play" },
                        Play(i),
                    )
                    .aria_label(format!("{playback_action} in Spotify · {item_description}")),
                )
            }
            if item.track && s.target.is_some() && connected {
                r = r.child(tool(cx, "Add to created playlist", "list-plus", Add(i)))
            }
            r = r.child(tool(cx, "Copy Spotify link", "copy", Copy(i)));
            if !item.track {
                r = r.child(tool(cx, "Browse playlist", "chevron-right", Browse(i)))
            }
            list = list.child(r)
        }
        if !s.items.is_empty() {
            body = body.child(list);
        }
        if s.next || s.offset > 0 {
            body = body.child(
                row()
                    .justify_between()
                    .when(s.offset > 0, |v| {
                        v.child(link(cx, "Previous", action(Previous)))
                    })
                    .when(s.next, |v| v.child(link(cx, "More", action(Next)))),
            );
        }
        let mut content = row().items_start().gap(px(16.)).flex_1().min_h_0();
        if wide {
            let cover = self.cover.picture.clone().unwrap_or_else(cover::record);
            let side = (playlist::available_height() - 206.).clamp(120., 216.);
            content = content.child(
                material::surface(col(), Level::Well)
                    .p(px(10.))
                    .rounded(px(look().corner(16.)))
                    .w(px(side + 22.))
                    .gap(px(8.))
                    .child(img(cover).size(px(side)).rounded(px(look().corner(10.))))
                    .child(
                        txt(
                            if self.playback.title.is_empty() {
                                "Study music".into()
                            } else {
                                self.playback.title.clone()
                            },
                            ty::BODY,
                            c.ink,
                        )
                        .truncate(),
                    )
                    .child(
                        txt(
                            if self.playback.artist.is_empty() {
                                "Hall Pass".into()
                            } else {
                                self.playback.artist.clone()
                            },
                            ty::META,
                            c.soft,
                        )
                        .truncate(),
                    )
                    .when(self.ready(), |v| v.child(self.transport(cx, true))),
            );
        }
        col()
            .h(px(playlist::available_height().min(
                if s.tab == Tab::Picks && s.items.len() <= 4 {
                    438.
                } else {
                    548.
                },
            ) - 26.))
            .gap(px(12.))
            .child(
                row()
                    .gap(px(6.))
                    .child(playlist::small(cx, "Mini player", "shrink", Action::Back))
                    .child(title("Spotify", ty::ROW_TITLE))
                    .child(div().flex_1())
                    .when(connected || self.browser.storage_error.is_some(), |v| {
                        v.child(link(cx, "Sign out", action(Logout)))
                    })
                    .child(self.close_button(cx)),
            )
            .child(
                content.child(
                    div()
                        .id(("music-library", s.generation as usize))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_y_scroll()
                        .child(body),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{State, active_track_status};

    #[test]
    fn active_track_status_requires_matching_track_and_confirmed_playback() {
        assert_eq!(
            active_track_status(true, &State::Playing),
            Some("Now playing")
        );
        assert_eq!(active_track_status(true, &State::Paused), Some("Paused"));
        for state in [
            State::Idle,
            State::Opening,
            State::Missing,
            State::Closed,
            State::Denied,
            State::Error,
        ] {
            assert_eq!(active_track_status(true, &state), None);
        }
        for state in [State::Playing, State::Paused] {
            assert_eq!(active_track_status(false, &state), None);
        }
    }
}
