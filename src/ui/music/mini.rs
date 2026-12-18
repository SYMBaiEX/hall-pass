use super::*;
use playlist::{Action, act};

pub(super) const TRANSPORT_TAB_START: isize = -3;

pub(super) struct Mini {
    group: FocusHandle,
    pub toggle: FocusHandle,
    previous: FocusHandle,
    next: FocusHandle,
    hovered: bool,
    focused: bool,
    fade: Instant,
    from: f32,
    timer: u64,
}
impl Mini {
    pub fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let group = cx.focus_handle();
        let previous = cx
            .focus_handle()
            .tab_stop(true)
            .tab_index(TRANSPORT_TAB_START);
        let toggle = cx
            .focus_handle()
            .tab_stop(true)
            .tab_index(TRANSPORT_TAB_START + 1);
        let next = cx
            .focus_handle()
            .tab_stop(true)
            .tab_index(TRANSPORT_TAB_START + 2);
        cx.on_focus_in(&group, w, |s, _, cx| {
            s.player.mini.focused = true;
            cx.notify()
        })
        .detach();
        cx.on_focus_out(&group, w, |s, _, _, cx| {
            s.player.mini.focused = false;
            cx.notify()
        })
        .detach();
        let owner = w.window_handle();
        cx.observe_keystrokes(move |s, event, w, cx| {
            if event.keystroke.key != "tab" || w.window_handle() != owner || !s.player.open {
                return;
            }
            if s.player.mini.sync_focus(w, cx) {
                cx.notify()
            }
        })
        .detach();
        Self {
            group,
            toggle,
            previous,
            next,
            hovered: false,
            focused: false,
            fade: Instant::now(),
            from: 0.,
            timer: 0,
        }
    }
    #[cfg(feature = "visual-tests")]
    pub fn revealed(&self) -> bool {
        self.focused || self.hovered
    }
    fn focus_inside(&self, w: &Window, cx: &App) -> bool {
        w.focused(cx).is_some_and(|focus| {
            focus == self.group
                || focus == self.toggle
                || focus == self.previous
                || focus == self.next
        })
    }
    pub fn first(&self) -> &FocusHandle {
        &self.previous
    }
    pub fn reveal(&mut self) {
        self.focused = true
    }
    pub fn sync_focus(&mut self, w: &Window, cx: &App) -> bool {
        let focused = self.focus_inside(w, cx);
        let changed = self.focused != focused;
        self.focused = focused;
        changed
    }
    fn hover(&mut self, hovered: bool, w: &Window, cx: &App) -> bool {
        if hovered == self.hovered {
            return false;
        }
        self.from = self.fraction();
        self.hovered = hovered;
        self.fade = Instant::now();
        if !hovered && !self.focus_inside(w, cx) {
            self.focused = false;
        }
        true
    }
    pub fn leave(&mut self) {
        self.hovered = false;
        self.focused = false;
        self.from = 0.
    }
    fn fraction(&self) -> f32 {
        let t = (self.fade.elapsed().as_secs_f32() / 0.165).min(1.);
        let to = if self.hovered { 1. } else { 0. };
        self.from + (to - self.from) * t * t * (3. - 2. * t)
    }
    fn opacity(&self, w: &Window, reduced: bool) -> f32 {
        if self.focused && w.last_input_was_keyboard() {
            return 1.;
        }
        if reduced {
            return if self.hovered { 1. } else { 0. };
        }
        if self.fade.elapsed() < Duration::from_millis(165) {
            w.request_animation_frame()
        }
        self.fraction()
    }
    pub fn start_timer(&mut self, w: &Window, cx: &mut Cx) {
        self.timer += 1;
        let generation = self.timer;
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
                        if !p.open || p.mini.timer != generation {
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
}

fn clock(ms: u64) -> String {
    let seconds = ms / 1000;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
impl Playback {
    fn timing(&self, age: Duration) -> Option<(u64, u64)> {
        let duration = self.duration.filter(|n| *n > 0 && *n <= 86_400_000)?;
        let position = self.position.filter(|n| *n <= duration)?;
        let elapsed = match self.state {
            State::Playing if age <= Duration::from_secs(12) => position + age.as_millis() as u64,
            State::Paused => position,
            _ => return None,
        };
        Some((elapsed.min(duration), duration))
    }
}
fn time_strip(position: u64, duration: u64) -> Div {
    let elapsed = clock(position);
    let left = format!("−{}", clock(duration - position));
    let text = |t: String| {
        txt(t, ty::LABEL, 0xffffff)
            .font_family(look().mono())
            .line_height(px(16.))
            .flex_none()
    };
    row()
        .absolute()
        .bottom_0()
        .w_full()
        .h(px(44.))
        .rounded_b(px(look().corner(14.)))
        .px(px(12.))
        .pt(px(10.))
        .gap(px(9.))
        .bg(linear_gradient(
            180.,
            linear_color_stop(rgba(0x00000000), 0.),
            linear_color_stop(rgba(0x000000de), 0.59),
        ))
        .child(text(elapsed))
        .child(
            div()
                .flex_1()
                .h(px(4.))
                .rounded_full()
                .bg(rgba(0xffffff55))
                .child(
                    div()
                        .h_full()
                        .rounded_full()
                        .bg(rgb(0xffffff))
                        .w(relative(position as f32 / duration as f32)),
                ),
        )
        .child(text(left))
}

fn compact_time_strip(position: u64, duration: u64) -> Div {
    let c = colors();
    let elapsed = clock(position);
    let left = format!("−{}", clock(duration - position));
    let text = |t: String| {
        txt(t, ty::LABEL, c.soft)
            .font_family(look().mono())
            .line_height(px(14.))
            .flex_none()
    };
    row()
        .flex_none()
        .w_full()
        .h(px(16.))
        .gap(px(8.))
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
}
impl Player {
    fn overlay(&self, cx: &Cx) -> Stateful<Div> {
        let control = |verb, label: &'static str, symbol: &'static str, primary| {
            tap(cx, label, Act::Music(Control::Command(verb)))
                .when(primary, |v| v.track_focus(&self.mini.toggle))
                .when(matches!(verb, Verb::Previous), |v| {
                    v.track_focus(&self.mini.previous)
                })
                .when(matches!(verb, Verb::Next), |v| {
                    v.track_focus(&self.mini.next)
                })
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .size(px(if primary { 46. } else { 36. }))
                .bg(if primary {
                    rgba(0xffffffff)
                } else {
                    rgba(0x00000000)
                })
                .hover(move |v| {
                    v.bg(if primary {
                        rgba(0xe6e6e6ff)
                    } else {
                        rgba(0xffffff30)
                    })
                })
                .when(!primary, |v| {
                    v.focus_visible(|f| {
                        f.bg(rgba(0xffffff18))
                            .border_2()
                            .border_color(rgba(0xffffffe6))
                    })
                })
                .child(icon(
                    symbol,
                    if primary { mark::LARGE } else { mark::MEDIUM },
                    if primary { 0x111111 } else { 0xffffff },
                ))
        };
        let playing = self.playback.state == State::Playing;
        row()
            .id("album-controls")
            .track_focus(&self.mini.group)
            .rounded_full()
            .p(px(7.))
            .gap(px(6.))
            .bg(rgba(0x090909d9))
            .border_1()
            .border_color(rgba(0xffffff40))
            .shadow(material::contact())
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

    fn artwork(&self, w: &Window, cx: &Cx, side: f32, reduced: bool) -> impl IntoElement + use<> {
        let c = colors();
        let opacity = if self.playback.state == State::Playing {
            self.mini.opacity(w, reduced)
        } else {
            1.
        };
        let timing = self.playback.timing(self.sampled.elapsed());
        let cover = self.cover.picture.clone().unwrap_or_else(cover::record);
        div()
            .id("album")
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .w_full()
            .h(px(side))
            .bg(material::fill(Level::Well))
            .rounded(px(look().corner(14.)))
            .overflow_hidden()
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(|s, h: &bool, w, cx| {
                if s.player.mini.hover(*h, w, cx) {
                    cx.notify()
                }
            }))
            .when(
                side + 1. < Self::panel_width() - 2. * playlist::PAD - 2.,
                |v| {
                    v.child(
                        img(cover.clone())
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(ObjectFit::Cover)
                            .rounded(px(look().corner(14.)))
                            .opacity(0.23),
                    )
                },
            )
            .child(
                img(cover)
                    .size(px(side))
                    .rounded(px(look().corner(14.)))
                    .object_fit(ObjectFit::Contain),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(timing.is_some() && side < 150., |v| v.pb(px(25.)))
                    .opacity(opacity)
                    .rounded(px(look().corner(14.)))
                    .bg(rgba(0x00000024))
                    .child(self.overlay(cx)),
            )
            .when_some(timing, |v, (pos, dur)| v.child(time_strip(pos, dur)))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(look().corner(14.)))
                    .border_1()
                    .border_color(rgba(if c.ink > 0xaaaaaa {
                        0xffffff28
                    } else {
                        0x00000020
                    })),
            )
    }

    fn compact_artwork(&self, cx: &Cx, side: f32) -> impl IntoElement + use<> {
        let c = colors();
        let cover = self.cover.picture.clone().unwrap_or_else(cover::record);
        let inset = 8.;
        let thumb = side - 2. * inset;
        div()
            .id("album")
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .w_full()
            .h(px(side))
            .bg(material::fill(Level::Well))
            .rounded(px(look().corner(14.)))
            .overflow_hidden()
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(|s, h: &bool, w, cx| {
                if s.player.mini.hover(*h, w, cx) {
                    cx.notify()
                }
            }))
            .child(
                img(cover.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .rounded(px(look().corner(14.)))
                    .opacity(0.23),
            )
            .child(div().absolute().inset_0().bg(rgba(0x00000030)))
            .child(
                img(cover)
                    .absolute()
                    .left(px(inset))
                    .top(px(inset))
                    .size(px(thumb))
                    .rounded(px(look().corner(10.)))
                    .object_fit(ObjectFit::Cover),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.overlay(cx)),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(look().corner(14.)))
                    .border_1()
                    .border_color(rgba(if c.ink > 0xaaaaaa {
                        0xffffff28
                    } else {
                        0x00000020
                    })),
            )
    }

    pub(super) fn now_playing(&self, w: &Window, cx: &Cx, service: Service, reduced: bool) -> Div {
        let c = colors();
        let track = &self.playback;
        let short = viewport().height < 590.;
        let queue = self.browser.has_queue();
        let expanded = self.browser.queue_open() && queue;
        let room = playlist::available_height();
        let width = Self::panel_width() - playlist::PAD * 2. - 2.;
        let compact_queue = room < 495.;
        let queue_height = if compact_queue { 61. } else { 153. };
        let gap = if short { 6. } else { 10. };
        let chrome = 2. * playlist::PAD + 2. + 30. + 43. + layout::ACTION + 3. * gap;
        let side =
            (room - chrome - if expanded { queue_height + gap } else { 0. }).clamp(100., width);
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
        let label = format!("{title} · {artist}");
        let header = row()
            .flex_none()
            .justify_between()
            .child(
                tap(cx, "Choose music player", Act::Music(Control::Sources))
                    .flex()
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
                        txt(service.name(), ty::CONTROL, c.ink).font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(icon("chevron-down", mark::SMALL, c.soft)),
            )
            .child(
                row()
                    .gap(px(6.))
                    .when(track.state == State::Paused, |v| {
                        v.child(txt("Paused", ty::META, c.soft))
                    })
                    .child(
                        playlist::small(cx, "Study playlists", "disc-3", Action::Moods)
                            .bg(material::fill(Level::Well))
                            .border_1()
                            .border_color(rgb(c.edge))
                            .tooltip(|w, cx| {
                                gpui_component::tooltip::Tooltip::new("Study playlists")
                                    .build(w, cx)
                            }),
                    )
                    .when(true, |v| {
                        #[cfg(target_os = "macos")]
                        let v = v.child(studio::expand(cx));
                        v
                    })
                    .child(self.close_button(cx)),
            );
        let info = col()
            .id("track-label")
            .flex_none()
            .w_full()
            .gap(px(1.))
            .aria_label(label.clone())
            .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(label.clone()).build(w, cx))
            .child(
                txt(title, ty::SMALL_TITLE, c.ink)
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(px(23.))
                    .truncate(),
            )
            .child(
                txt(artist, ty::CONTROL, c.soft)
                    .line_height(px(19.))
                    .truncate(),
            );
        let actions = row()
            .flex_none()
            .gap(px(6.))
            .child(button(
                cx,
                "View current playlist",
                "list-music",
                act(Action::Current),
                false,
            ))
            .child(div().flex_1())
            .when(queue, |v| {
                v.child(chip(cx, "Up next", expanded, act(Action::Queue)).aria_expanded(expanded))
            })
            .when(!queue, |v| {
                v.child(link(cx, "Flow State", act(Action::Flow)))
            });
        if room < 360. {
            let gap = 8.;
            let side = 80.;
            let panel_cap = room * 0.82;
            let scroll_cap = (panel_cap - 2. * playlist::PAD - 2. - 30. - side - 2. * gap).max(72.);
            let timing = track.timing(self.sampled.elapsed());
            let mut secondary = col()
                .id("compact-player-secondary")
                .flex_none()
                .max_h(px(scroll_cap))
                .overflow_y_scroll()
                .gap(px(gap));
            secondary = secondary
                .when_some(timing, |v, (pos, dur)| {
                    v.child(compact_time_strip(pos, dur))
                })
                .child(info)
                .child(actions);
            if expanded {
                secondary = secondary.child(self.browser.queue_rows(compact_queue));
            }
            return col()
                .gap(px(gap))
                .flex_none()
                .child(header)
                .child(self.compact_artwork(cx, side))
                .child(secondary.when_some(self.browser.notice(), |v, t| {
                    v.child(txt(t, ty::META, c.soft))
                }));
        }
        col()
            .gap(px(gap))
            .flex_none()
            .child(header)
            .child(self.artwork(w, cx, side, reduced))
            .child(info)
            .child(actions)
            .when(expanded, |v| {
                v.child(self.browser.queue_rows(compact_queue))
            })
            .when_some(self.browser.notice(), |v, t| {
                v.child(txt(t, ty::META, c.soft))
            })
    }
    pub(super) fn panel_width() -> f32 {
        if viewport().height >= 740. {
            362.
        } else {
            338.
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, Playback, State, clock};
    #[test]
    fn timing_requires_a_real_sample_and_never_invents_a_seek() {
        let mut p = Playback {
            state: State::Playing,
            ..Default::default()
        };
        let age = Duration::from_secs(2);
        assert!(p.timing(age).is_none());
        p.position = Some(59_500);
        p.duration = Some(120_000);
        assert_eq!(clock(p.timing(age).unwrap().0), "1:01");
        assert!(p.timing(Duration::from_secs(120)).is_none());
        p.state = State::Paused;
        assert_eq!(p.timing(age).unwrap().0, 59500);
        p.position = Some(123_000);
        assert!(p.timing(age).is_none());
    }
}
