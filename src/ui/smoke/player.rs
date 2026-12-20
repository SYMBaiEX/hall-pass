//! Isolated music sessions only. Never send commands to a learner's players.
use super::{display::key, engineering::capture, *};
use appearance::{Appearance, Change, Scheme};
use music::{Control, playlist::Action};
pub(super) fn start(w: &Window, cx: &mut Cx) {
    cx.spawn_in(w, async move |this, cx| {
        let act = |cx: &mut AsyncWindowContext, a| {
            cx.update(|w, cx| this.update(cx, |v, cx| v.act(a, w, cx)).unwrap())
                .unwrap()
        };
        let music = |cx: &mut AsyncWindowContext, a| act(cx, Act::Music(a));
        #[cfg(target_os = "macos")]
        {
            use music::Service;
            let marker = home().join("resume-music");
            if !marker.exists() {
                assert!(!plugins::Plugins::load().restores_spotify());
                music(cx, Control::Select(Service::Spotify));
                assert!(plugins::Plugins::load().restores_spotify());
                std::fs::write(marker, "restart").unwrap();
                cx.update(|_, cx| cx.quit()).unwrap();
                return;
            }
            for _ in 0..80 {
                if this.update(cx, |s, _| s.player.sample().1).unwrap() {
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
            }
            this.update(cx, |s, _| {
                assert_eq!(
                    s.player.sample(),
                    (Some(Service::Spotify), true, "Courtyard in winter")
                );
                assert!(!s.player.open);
            })
            .unwrap();
            music(cx, Control::Select(Service::Apple));
            assert!(!plugins::Plugins::load().restores_spotify());
            music(cx, Control::Select(Service::Spotify));
            music(cx, Control::Disconnect);
            assert!(!plugins::Plugins::load().restores_spotify());
        }
        let state = |cx: &mut AsyncWindowContext, name: &str| {
            this.update(cx, |v, cx| v.player.example(name, cx)).unwrap()
        };
        let pause_center = |cx: &mut AsyncWindowContext| {
            cx.update(|w, cx| {
                this.update(cx, |s, _| s.player.clear_pause_hit_target())
                    .unwrap();
                w.refresh();
                w.draw(cx).clear(cx);
            })
            .unwrap();
            this.update(cx, |s, _| {
                s.player
                    .pause_hit_target()
                    .expect("rendered pause control is missing or clipped")
            })
            .unwrap()
        };
        for (i, scheme) in Scheme::ALL.into_iter().enumerate() {
            act(
                cx,
                Act::Settings(Change::Apply(Appearance {
                    scheme,
                    ..Default::default()
                })),
            );
            assert_eq!(look().scheme, scheme);
            for (width, height) in [(1320., 890.), (840., 540.), (480., 440.)] {
                cx.update(|w, cx| {
                    w.resize(size(px(width), px(height)));
                    w.simulate_mouse_move(point(px(450.), px(20.)), cx)
                })
                .unwrap();
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
                let tag = format!("music-{i}-{width}");
                music(cx, Control::Panel);
                capture(cx, &format!("{tag}-off")).await;
                for name in ["playing", "paused", "missing", "long", "plain", "queue"] {
                    state(cx, name);
                    if name == "queue" {
                        music(cx, Control::Browse(Action::Queue))
                    }
                    capture(cx, &format!("{tag}-{name}")).await;
                    if name == "playing" {
                        let center = pause_center(cx);
                        cx.update(|w, cx| w.simulate_mouse_move(center, cx))
                            .unwrap();
                        cx.background_executor()
                            .timer(Duration::from_millis(200))
                            .await;
                        capture(cx, &format!("{tag}-hover")).await;
                        this.update(cx, |s, _| assert!(s.player.revealed(), "hover {tag}"))
                            .unwrap();
                        cx.update(|w, cx| w.simulate_mouse_move(point(px(450.), px(20.)), cx))
                            .unwrap();
                        if i == 0 {
                            cx.background_executor()
                                .timer(Duration::from_millis(200))
                                .await;
                            for _ in 0..6 {
                                key(cx, "tab");
                                if this.update(cx, |s, _| s.player.revealed()).unwrap() {
                                    break;
                                }
                            }
                            capture(cx, &format!("{tag}-key")).await;
                            this.update(cx, |s, _| assert!(s.player.revealed(), "keyboard {tag}"))
                                .unwrap();
                            key(cx, if width == 480. { "space" } else { "enter" });
                            cx.background_executor()
                                .timer(Duration::from_millis(130))
                                .await;
                            this.update(cx, |s, _| {
                                let (_, playing, title) = s.player.sample();
                                assert!(
                                    !playing || title != "Courtyard in winter",
                                    "key activation {tag}"
                                );
                            })
                            .unwrap();
                            state(cx, "playing");
                        }

                        let center = pause_center(cx);
                        let delta = cx
                            .update(|w, _| {
                                let size = w.viewport_size();
                                center - point(size.width / 2., size.height / 2.)
                            })
                            .unwrap();
                        display::click(cx, delta.x.into(), delta.y.into());
                        cx.background_executor()
                            .timer(Duration::from_millis(120))
                            .await;
                        this.update(cx, |s, _| {
                            assert!(!s.player.sample().1, "pause hit target {tag}")
                        })
                        .unwrap();
                        cx.update(|w, cx| w.simulate_mouse_move(point(px(450.), px(20.)), cx))
                            .unwrap();
                    }
                }
                music(cx, Control::Browse(Action::Queue));
                music(cx, Control::Browse(Action::Moods));
                capture(cx, &format!("{tag}-moods")).await;
                music(cx, Control::Browse(Action::Pick(2)));
                key(cx, "escape");
                this.update(cx, |s, _| {
                    assert!(s.player.open && !s.player.browser_visible())
                })
                .unwrap();
                #[cfg(target_os = "macos")]
                {
                    music(
                        cx,
                        Control::Browse(Action::Studio(music::studio::Command::Open)),
                    );
                    capture(cx, &format!("{tag}-library")).await;
                    key(cx, "escape");
                    this.update(cx, |s, cx| {
                        s.player.sample_spotify();
                        cx.notify()
                    })
                    .unwrap();
                    music::playlist::reset_compact_playlist_bounds();
                    capture(cx, &format!("{tag}-tracks")).await;
                    let delta = cx
                        .update(|w, _| {
                            let (track, count) = music::playlist::compact_playlist_bounds();
                            let viewport = w.viewport_size();
                            assert!(track.size.height >= px(30.));
                            assert!(track.bottom() <= count.top());
                            assert!(count.bottom() <= viewport.height - px(layout::STUDY_BAR));
                            track.center() - point(viewport.width / 2., viewport.height / 2.)
                        })
                        .unwrap();
                    display::click(cx, delta.x.into(), delta.y.into());
                    let mut track_index = 2;
                    cx.background_executor()
                        .timer(Duration::from_millis(130))
                        .await;
                    this.update(cx, |s, _| {
                        assert!(s.player.browser_visible());
                        // The synthetic transport returns a fixed title for starts;
                        // the selected ID proves which row received the click.
                        assert!(s.player.sample_playlist_track_is_current(track_index));
                        assert!(s.player.sample().1);
                        assert_eq!(s.player.sample().2, "Evening light");
                    })
                    .unwrap();
                    if i == 0 && width == 480. {
                        cx.update(|w, cx| {
                            let (track, _) = music::playlist::compact_playlist_bounds();
                            let position = track.center();
                            w.simulate_mouse_move(position, cx);
                            w.dispatch_event(
                                PlatformInput::Scroll(ScrollEvent {
                                    position,
                                    delta: ScrollDelta::Pixels(point(px(0.), px(-200_000.))),
                                    ..Default::default()
                                }),
                                cx,
                            );
                        })
                        .unwrap();
                        capture(cx, &format!("{tag}-tracks-end")).await;
                        let delta = cx
                            .update(|w, _| {
                                let (track, count) = music::playlist::last_playlist_bounds();
                                let viewport = w.viewport_size();
                                assert!(track.size.height >= px(30.));
                                assert!(track.bottom() <= count.top());
                                assert!(count.bottom() <= viewport.height - px(layout::STUDY_BAR));
                                track.center() - point(viewport.width / 2., viewport.height / 2.)
                            })
                            .unwrap();
                        display::click(cx, delta.x.into(), delta.y.into());
                        track_index = 5;
                        cx.background_executor()
                            .timer(Duration::from_millis(130))
                            .await;
                        this.update(cx, |s, _| {
                            assert!(s.player.sample_playlist_track_is_current(track_index));
                            assert!(s.player.sample().1);
                        })
                        .unwrap();
                    }
                    // Click the active row three times without waiting for the bridge.
                    for expected in [false, true, false] {
                        music(cx, Control::Browse(Action::Play(Some(track_index))));
                        this.update(cx, |s, _| assert_eq!(s.player.sample().1, expected))
                            .unwrap();
                    }
                    cx.background_executor()
                        .timer(Duration::from_millis(130))
                        .await;
                    key(cx, "escape");
                    this.update(cx, |s, _| {
                        assert!(!s.player.sample().1);
                        assert_eq!(s.player.sample().2, "Evening light")
                    })
                    .unwrap();
                }
                music(cx, Control::Sources);
                key(cx, "escape");
                this.update(cx, |s, _| {
                    assert!(s.player.open, "unexpected close {tag}");
                    assert!(!s.player.browser_visible(), "still in sources {tag}")
                })
                .unwrap();
                key(cx, "escape");
                this.update(cx, |s, _| assert!(!s.player.open)).unwrap();
                capture(cx, &format!("{tag}-bar")).await;
                music(cx, Control::Disconnect);
            }
        }
        #[cfg(target_os = "macos")]
        {
            act(cx, Act::Settings(Change::Apply(Appearance::default())));
            for (width, height) in [(1320., 890.), (480., 440.)] {
                cx.update(|w, _| w.resize(size(px(width), px(height))))
                    .unwrap();
                state(cx, "playing");
                music(cx, Control::Panel);
                for (scenario, expected) in [
                    ("playing", Some("Now playing")),
                    ("paused", Some("Paused")),
                    ("idle", None),
                    ("error", None),
                    ("other-provider", None),
                    ("different-track", None),
                ] {
                    this.update(cx, |s, cx| {
                        assert_eq!(s.player.sample_studio_tracks(scenario, cx), expected);
                        assert!(s.player.open && s.player.browser_visible());
                        cx.notify();
                    })
                    .unwrap();
                    capture(cx, &format!("studio-{width}-{scenario}")).await;
                }
                key(cx, "escape");
                key(cx, "escape");
                music(cx, Control::Disconnect);
                this.update(cx, |s, _| assert!(!s.player.open)).unwrap();
            }
        }
        cx.update(|w, _| w.resize(size(px(1320.), px(890.))))
            .unwrap();
        act(cx, Act::Settings(Change::Apply(Appearance::default())));
        act(cx, Act::Settings(Change::Toggle));
        act(cx, Act::Settings(Change::Tab(2)));
        capture(cx, "music-settings").await;
        act(cx, Act::Settings(Change::Toggle));
        #[cfg(target_os = "macos")]
        music(cx, Control::Select(music::Service::Spotify));
        act(cx, Act::Settings(Change::InstallMusic(false)));
        this.update(cx, |s, _| assert!(!s.plugins.music && !s.player.open))
            .unwrap();
        capture(cx, "music-uninstalled").await;
        act(cx, Act::Settings(Change::InstallMusic(true)));
        this.update(cx, |s, _| assert!(s.plugins.music)).unwrap();
        #[cfg(target_os = "macos")]
        assert!(!plugins::Plugins::load().restores_spotify());
        std::fs::write(home().join("complete"), "music").unwrap();
        println!("Verified study music in seven themes at full, compact and minimum size");
        cx.update(|_, cx| cx.quit()).unwrap()
    })
    .detach()
}
