//! Dispatch genuine GPUI events only to the isolated smoke-test window.
use super::*;
use std::cell::RefCell;
use std::collections::HashMap;
thread_local! {
 static PROBE:RefCell<HashMap<&'static str,Point<Pixels>>>=RefCell::new(HashMap::new());
}
pub(in crate::ui) fn remember(label: &'static str, at: Point<Pixels>) {
    PROBE.with_borrow_mut(|map| map.insert(label, at));
}
pub(in crate::ui) fn probe(control: Stateful<Div>, label: &'static str) -> Stateful<Div> {
    control.relative().child(
        canvas(move |b, _, _| remember(label, b.center()), |_, _, _, _| ())
            .absolute()
            .inset_0(),
    )
}
pub(super) fn locate(label: &str) -> Point<Pixels> {
    PROBE.with_borrow(|m| {
        *m.get(label)
            .unwrap_or_else(|| panic!("Missing {label}. Visible: {m:?}"))
    })
}
fn redraw(cx: &mut AsyncWindowContext) {
    cx.update(|w, cx| {
        PROBE.with_borrow_mut(|m| m.clear());
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap()
}
pub(super) fn click(cx: &mut AsyncWindowContext, label: &str) {
    redraw(cx);
    let dest = locate(label);
    let delta = cx
        .update(|w, _| dest - point(w.viewport_size().width / 2., w.viewport_size().height / 2.))
        .unwrap();
    display::click(cx, delta.x.into(), delta.y.into());
}
async fn wait(cx: &mut AsyncWindowContext, ms: u64) {
    cx.background_executor()
        .timer(Duration::from_millis(ms))
        .await;
    redraw(cx)
}
// Suggestions appear only after the voice and typewriter have settled.
// Wait for the actual control so changing speech cadence cannot race a click.
async fn wait_for_reply(cx: &mut AsyncWindowContext, this: &WeakEntity<Hall>) {
    for _ in 0..120 {
        wait(cx, 50).await;
        if this.update(cx, |h, _| h.chat.incoming().is_none()).unwrap() {
            return;
        }
    }
    panic!("Guide did not finish its reply");
}

async fn wait_for_choice(cx: &mut AsyncWindowContext, label: &str) {
    for _ in 0..100 {
        wait(cx, 80).await;
        if PROBE.with_borrow(|map| map.contains_key(label)) {
            return;
        }
    }
    panic!("Guide did not offer {label} after the reply");
}
async fn drag(
    cx: &mut AsyncWindowContext,
    label: &str,
    steps: usize,
    dx: f32,
    dy: f32,
) -> Point<Pixels> {
    redraw(cx);
    let start = locate(label);
    cx.update(|w, cx| {
        w.simulate_mouse_move(start, cx);
        w.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: start,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
    })
    .unwrap();
    for index in 1..=steps {
        let position = start - point(px(index as f32 * dx), px(index as f32 * dy));
        cx.update(|w, cx| {
            w.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Modifiers::default(),
                }),
                cx,
            );
        })
        .unwrap();
        wait(cx, 16).await;
    }
    redraw(cx);
    if PROBE.with_borrow(|m| m.contains_key("Live portrait")) {
        // Measure while the pointer is held, before spring-back or a pause
        // caused by handing focus back to another application.
        let moved = (start.x - locate("Live portrait").x) * dx.signum();
        assert!(moved > px(25.), "Portrait moved {moved:?} while held");
    }
    let position = start - point(px(steps as f32 * dx), px(steps as f32 * dy));
    cx.update(|w, cx| {
        w.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })
    .unwrap();
    position
}
pub(super) fn start(w: &Window, cx: &mut Cx) {
    // A failed test in a native event callback cannot unwind through AppKit.
    // Report the assertion to the smoke runner without opening Crash Reporter.
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        report(info);
        std::process::exit(1);
    }));
    cx.spawn_in(w, async move |this, cx| {
        wait(cx, 450).await;
        let act = |cx: &mut AsyncWindowContext, action| {
            cx.update(|w, cx| this.update(cx, |h, cx| h.act(action, w, cx)).unwrap())
                .unwrap();
        };
        let verify = |cx: &mut AsyncWindowContext, expected| {
            this.update(cx, |h, _| assert_eq!(h.page, expected))
                .unwrap();
        };
        let compose = |cx: &mut AsyncWindowContext, text: &'static str| {
            cx.update(|w, cx| {
                this.update(cx, |h, cx| {
                    h.chat.composer.update(cx, |field, cx| {
                        field.set_value(text, w, cx);
                        field.focus(w, cx);
                    });
                })
                .unwrap()
            })
            .unwrap();
        };
        click(cx, "Wisp");
        wait(cx, 300).await;
        click(cx, "Open Guide");
        verify(cx, Page::Guide);
        wait(cx, 400).await;
        engineering::capture(cx, "guide-setup").await;
        click(cx, "Luma");
        wait(cx, 100).await;
        assert_eq!(look().crew.selected, wisp::Character::Wisp);
        engineering::capture(cx, "guide-luma").await;
        click(cx, "Rose");
        wait(cx, 150).await;
        assert_eq!(look().crew.dye(), None);
        cx.update(|w, cx| {
            this.update(cx, |h, cx| {
                h.chat.field.update(cx, |field, cx| {
                    field.set_value("Nova", w, cx);
                    field.focus(w, cx);
                });
            })
            .unwrap()
        })
        .unwrap();
        display::key(cx, "enter");
        engineering::capture(cx, "guide-named").await;
        assert_eq!(look().crew.selected, wisp::Character::Luma);
        assert_eq!(look().crew.dye(), Some(0xee78bd));
        compose(cx, "I'm stuck");
        display::key(cx, "enter");
        engineering::capture(cx, "guide-typing").await;
        wait(cx, 990).await;
        engineering::capture(cx, "guide-ink").await;
        this.update(cx, |h, cx| {
            assert_eq!(h.chat.topic, wisp::Choice::Stuck);
            assert!(h.chat.composer.read(cx).value().is_empty());
        })
        .unwrap();
        this.update(cx, |h, _| {
            assert_eq!(h.chat.name(wisp::Character::Luma), "Nova")
        })
        .unwrap();
        click(cx, "Customize guide");
        engineering::capture(cx, "edit-Wisp").await;
        click(cx, "Wisp");
        engineering::capture(cx, "preview-Wisp").await;
        click(cx, "Save guide");
        engineering::capture(cx, "guide-switched").await;
        this.update(cx, |h, cx| {
            assert_eq!(h.chat.topic, wisp::Choice::Start);
            assert_eq!(h.chat.field.read(cx).value().as_ref(), "Wisp")
        })
        .unwrap();
        click(cx, "Customize guide");
        engineering::capture(cx, "edit-Luma").await;
        click(cx, "Luma");
        engineering::capture(cx, "preview-Luma").await;
        click(cx, "Save guide");
        wait(cx, 100).await;
        this.update(cx, |h, cx| {
            assert_eq!(h.chat.topic, wisp::Choice::Stuck);
            assert_eq!(h.chat.field.read(cx).value().as_ref(), "Nova")
        })
        .unwrap();
        assert_eq!(look().crew.dye(), Some(0xee78bd));
        engineering::capture(cx, "guide-history").await;
        click(cx, "New chat");
        wait(cx, 150).await;
        this.update(cx, |h, _| assert_eq!(h.chat.topic, wisp::Choice::Start))
            .unwrap();
        compose(cx, "quiz me");
        display::key(cx, "enter");
        wait(cx, 200).await;
        click(cx, "Chat history");
        wait(cx, 200).await;
        // Filter on reply text and rename the result through the keyboard.
        cx.update(|w, cx| {
            this.update(cx, |h, cx| {
                h.chat
                    .active_input()
                    .update(cx, |s, cx| s.set_value("smallest example", w, cx))
            })
            .unwrap()
        })
        .unwrap();
        wait(cx, 160).await;
        click(cx, "Rename");
        wait(cx, 160).await;
        cx.update(|w, cx| {
            this.update(cx, |h, cx| {
                h.chat.active_input().update(cx, |s, cx| {
                    s.set_value("Working through a problem", w, cx);
                    s.focus(w, cx);
                })
            })
            .unwrap()
        })
        .unwrap();
        display::key(cx, "enter");
        wait(cx, 170).await;
        click(cx, "Pin");
        engineering::capture(cx, "guide-chats").await;
        click(cx, "Rename");
        wait(cx, 180).await;
        click(cx, "Save");
        wait(cx, 180).await;
        click(cx, "Delete chat");
        engineering::capture(cx, "guide-delete").await;
        click(cx, "Cancel");
        wait(cx, 180).await;
        click(cx, "Delete chat");
        wait(cx, 180).await;
        click(cx, "Delete");
        wait(cx, 180).await;
        click(cx, "Open conversation");
        wait(cx, 180).await;
        this.update(cx, |h, _| assert_eq!(h.chat.topic, wisp::Choice::Stuck))
            .unwrap();
        click(cx, "New chat");
        this.update(cx, |h, _| assert_eq!(h.chat.topic, wisp::Choice::Start))
            .unwrap();
        act(cx, Act::Chat(wisp::Choice::EditGuide));
        act(cx, Act::Chat(wisp::Choice::ResetName));
        act(cx, Act::Chat(wisp::Choice::Save));
        act(
            cx,
            Act::Settings(appearance::Change::Apply(appearance::Appearance::default())),
        );
        engineering::capture(cx, "guide-page").await;
        let start = locate("Live portrait");
        let dx = if start.x < locate("Portrait origin").x {
            -4.
        } else {
            4.
        };
        drag(cx, "Live portrait", 18, dx, -3.).await;
        wait(cx, 50).await;
        this.update(cx, |h, _| assert_eq!(h.chat.topic, wisp::Choice::Start))
            .unwrap();
        wait(cx, 550).await;
        // Drive a second harness offline through the real composer and GPUI tools.
        if std::env::var_os("HALL_PASS_CHAT_TEST").is_some() {
            let control = |c| Act::Settings(appearance::Change::Agent(c));
            use wisp::AgentControl as A;
            click(cx, "Chat settings");
            act(cx, control(A::Connect(1)));
            wait(cx, 300).await;
            act(cx, control(A::Model(1)));
            act(cx, control(A::Model(0)));
            act(cx, control(A::Effort(0)));
            engineering::capture(cx, "chat-provider").await;
            #[cfg(target_os = "macos")]
            {
                click(cx, "Reasoning effort");
                wait(cx, 120).await;
                engineering::capture(cx, "chat-effort-menu").await;
                display::key(cx, "escape");
                wait(cx, 80).await;
                this.update(cx, |h, _| assert!(h.settings.open)).unwrap();
            }
            act(cx, Act::Settings(appearance::Change::Toggle));
            compose(cx, "How does indexing work in Python?");
            display::key(cx, "shift-enter");
            wait(cx, 100).await;
            this.update(cx, |h, cx| {
                assert!(h.chat.composer.read(cx).value().contains('\n'))
            })
            .unwrap();
            display::key(cx, "enter");
            wait(cx, 640).await;
            this.update(cx, |h, _| {
                let partial = h
                    .chat
                    .incoming()
                    .expect("Reply skipped the animated stream");
                assert!(!partial.is_empty() && !partial.ends_with("print?"));
            })
            .unwrap();
            // Clicking the portrait while words arrive must not restart delivery.
            act(cx, Act::Chat(wisp::Choice::Wave));
            engineering::capture(cx, "chat-writing").await;
            wait_for_reply(cx, &this).await;
            engineering::capture(cx, "chat-reply").await;
            this.update(cx, |h, _| {
                assert_eq!(h.chat.topic, wisp::Choice::AgentReply)
            })
            .unwrap();
            click(cx, "Guide action");
            verify(cx, Page::Practice);
            act(cx, Act::Back);
            click(cx, "New chat");
            wait(cx, 150).await;
            click(cx, "What should I study next?");
            wait_for_reply(cx, &this).await;
            engineering::capture(cx, "chat-lesson").await;
            click(cx, "Draft follow-up");
            wait(cx, 120).await;
            this.update(cx, |h, cx| {
                assert_eq!(
                    h.chat.composer.read(cx).value().as_ref(),
                    "Can you give me a hint?"
                );
                assert!(h.chat.at_latest());
            })
            .unwrap();
            click(cx, "Guide action");
            wait(cx, 150).await;
            this.update(cx, |h, _| assert!(matches!(h.page, Page::Study(_))))
                .unwrap();
            act(cx, Act::Back);
            wait(cx, 150).await;
            display::key(cx, "enter");
            wait_for_reply(cx, &this).await;
            this.update(cx, |h, cx| {
                assert!(h.chat.composer.read(cx).value().is_empty());
                assert_eq!(h.chat.topic, wisp::Choice::AgentReply);
                let file = hall_pass::read(&home().join("guide-chat-wisp.json")).unwrap();
                let book: serde_json::Value = serde_json::from_slice(&file).unwrap();
                let turns = book["threads"][0]["turns"].as_array().unwrap();
                assert_eq!(
                    turns.last().unwrap()["reply"],
                    "How many days are in a week?"
                );
            })
            .unwrap();
            compose(cx, "long response");
            display::key(cx, "enter");
            wait(cx, 880).await;
            this.update(cx, |h, _| assert!(h.chat.at_latest())).unwrap();
            let position = this
                .update(cx, |h, _| h.chat.scroll.bounds().center())
                .unwrap();
            cx.update(|w, cx| {
                w.dispatch_event(
                    PlatformInput::Scroll(ScrollEvent {
                        position,
                        delta: ScrollDelta::Pixels(point(px(0.), px(280.))),
                        ..Default::default()
                    }),
                    cx,
                );
            })
            .unwrap();
            wait(cx, 150).await;
            let offset = this.update(cx, |h, _| h.chat.scroll.offset()).unwrap();
            wait_for_reply(cx, &this).await;
            engineering::capture(cx, "chat-scrolled").await;
            if !this
                .update(cx, |h, _| {
                    !h.chat.at_latest() && h.chat.scroll.offset() == offset
                })
                .unwrap()
                || !PROBE.with_borrow(|map| map.contains_key("Latest"))
            {
                eprintln!("Transcript lost the reader's position or missing Latest control");
                cx.update(|_, cx| cx.quit()).unwrap();
                return;
            }
            click(cx, "Latest");
            wait(cx, 150).await;
            this.update(cx, |h, _| assert!(h.chat.at_latest())).unwrap();
            compose(cx, "stop me");
            display::key(cx, "enter");
            wait(cx, 150).await;
            click(cx, "Stop");
            wait(cx, 180).await;
            this.update(cx, |h, _| {
                assert_eq!(h.chat.topic, wisp::Choice::Interrupted)
            })
            .unwrap();
            std::fs::write(home().join("complete"), "chat").unwrap();
            cx.update(|_, cx| cx.quit()).unwrap();
            return;
        }
        compose(cx, "Hi Wisp!");
        click(cx, "Send");
        wait_for_choice(cx, "Quiz me").await;
        engineering::capture(cx, "guide-greet").await;
        click(cx, "Quiz me");
        wait_for_choice(cx, "16").await;
        engineering::capture(cx, "guide-quiz").await;
        click(cx, "16");
        wait(cx, 1850).await;
        engineering::capture(cx, "guide-answer").await;
        this.update(cx, |h, _| {
            assert_eq!(h.chat.topic, wisp::Choice::Answer(0, 2))
        })
        .unwrap();
        verify(cx, Page::Guide);
        act(cx, Act::Chat(wisp::Choice::Start));
        engineering::capture(cx, "guide-ready").await;
        click(cx, "What should I study next?");
        wait_for_choice(cx, "Open lesson").await;
        engineering::capture(cx, "guide-next").await;
        click(cx, "Open lesson");
        wait(cx, 100).await;
        let study = this
            .update(cx, |h, _| {
                assert!(matches!(h.page, Page::Study(_)));
                h.page.clone()
            })
            .unwrap();
        wait(cx, 500).await;
        click(cx, "Wisp");
        wait(cx, 480).await;
        engineering::capture(cx, "lesson-popover").await;
        click(cx, "Chat history");
        engineering::capture(cx, "lesson-chats").await;
        click(cx, "Open conversation");
        wait(cx, 200).await;
        click(cx, "Lesson hint");
        wait(cx, 3400).await;
        engineering::capture(cx, "lesson-hint").await;
        verify(cx, study.clone());
        this.update(cx, |h, _| {
            assert_eq!(h.chat.topic, wisp::Choice::LessonHint);
            let Page::Study(key) = &h.page else {
                unreachable!()
            };
            let item = h.lib.lookup(key).unwrap().3;
            let file = hall_pass::read(&home().join("guide-chat-wisp.json")).unwrap();
            let book: serde_json::Value = serde_json::from_slice(&file).unwrap();
            let log = book["threads"][0]["turns"].as_array().unwrap();
            let reply = log.last().unwrap()["reply"].as_str().unwrap();
            assert!(reply.contains(&item.title) && reply.contains(item.exercise.hint.trim()));
            assert_eq!(log[0]["question"], "Hi Wisp!");
        })
        .unwrap();
        compose(cx, "What is my assignment?");
        display::key(cx, "enter");
        engineering::capture(cx, "lesson-typing").await;
        display::key(cx, "escape");
        wait(cx, 230).await;
        verify(cx, study.clone());
        assert!(!PROBE.with_borrow(|m| m.contains_key("Open Guide")));
        click(cx, "Wisp");
        wait(cx, 470).await;
        click(cx, "Open Guide");
        wait(cx, 2600).await;
        verify(cx, Page::Guide);
        this.update(cx, |h, _| {
            assert_eq!(h.chat.topic, wisp::Choice::LessonTask)
        })
        .unwrap();
        engineering::capture(cx, "lesson-shared").await;
        act(cx, Act::Back);
        verify(cx, study);
        act(cx, Act::Back);
        verify(cx, Page::Guide);
        act(cx, Act::Go(Page::Home));
        wait(cx, 350).await;
        // Exercise the actual cards and swatches in the full-width settings dialog.
        let settings = |cx: &mut AsyncWindowContext, change| {
            cx.update(|w, cx| {
                this.update(cx, |h, cx| h.act(Act::Settings(change), w, cx))
                    .unwrap()
            })
            .unwrap();
        };
        use appearance::Change;
        settings(cx, Change::Toggle);
        settings(cx, Change::Tab(5));
        wait(cx, 150).await;
        for &id in wisp::Character::ALL {
            click(cx, id.name());
            wait(cx, 80).await;
            assert_eq!(look().crew.selected, id);
            assert_eq!(look().crew.dye(), None);
            click(cx, "Coral");
            wait(cx, 80).await;
            assert_eq!(look().crew.dye(), Some(0xef5768));
            if id == wisp::Character::Luma {
                engineering::capture(cx, "guide-colors").await;
            }
        }
        click(cx, "Wisp");
        wait(cx, 80).await;
        assert_eq!(look().crew.selected, wisp::Character::Wisp);
        assert_eq!(look().crew.dye(), Some(0xef5768));
        click(cx, "Original");
        wait(cx, 80).await;
        assert_eq!(look().crew.dye(), None);
        click(cx, "Byte");
        settings(cx, Change::Toggle);
        wait(cx, 300).await;
        click(cx, "Byte");
        wait(cx, 250).await;
        engineering::capture(cx, "byte-hello").await;
        click(cx, "Close guide");
        settings(cx, Change::Apply(appearance::Appearance::default()));
        wait(cx, 300).await;
        let start = locate("Wisp");
        println!("Start {start:?}");
        click(cx, "Wisp");
        wait(cx, 280).await;
        engineering::capture(cx, "hello").await;
        click(cx, "Take a tour");
        for i in 0..6 {
            wait(cx, 900).await;
            println!("Tour {i} {:?}", locate("Wisp"));
            engineering::capture(cx, &format!("stop-{i}")).await;
            if PROBE.with_borrow(|m| m.contains_key("Finish")) {
                assert!(i >= 2);
                click(cx, "Finish");
                break;
            }
            click(cx, "Next");
        }
        wait(cx, 900).await;
        assert!((locate("Wisp").x - start.x).abs() < px(5.));
        let position = drag(cx, "Wisp", 32, 12., 6.).await;
        wait(cx, 700).await;
        assert!((locate("Wisp").x - position.x).abs() < px(6.));
        assert!(!PROBE.with_borrow(|m| m.contains_key("Take a tour")));
        click(cx, "Wisp");
        wait(cx, 140).await;
        click(cx, "Shrink");
        wait(cx, 400).await;
        engineering::capture(cx, "orb").await;
        click(cx, "Wisp");
        wait(cx, 400).await;
        click(cx, "Search");
        wait(cx, 180).await;
        cx.update(|_, cx| this.update(cx, |h, _| assert!(h.finder.open)).unwrap())
            .unwrap();
        display::key(cx, "escape");
        wait(cx, 200).await;
        cx.update(|w, cx| this.update(cx, |h, cx| h.act(Act::Motion, w, cx)).unwrap())
            .unwrap();
        wait(cx, 100).await;
        click(cx, "Wisp");
        wait(cx, 100).await;
        click(cx, "Take a tour");
        wait(cx, 80).await;
        let at = locate("Wisp");
        wait(cx, 300).await;
        assert_eq!(locate("Wisp"), at);
        display::key(cx, "escape");
        wait(cx, 100).await;
        assert!(!PROBE.with_borrow(|m| m.contains_key("Next")));
        click(cx, "Wisp");
        wait(cx, 100).await;
        for scheme in appearance::Scheme::ALL {
            use appearance::{Appearance, Change, Scheme, Style};
            let a = Appearance {
                scheme,
                style: match scheme {
                    Scheme::Grove => Style::Terminal,
                    Scheme::Glacier => Style::Studio,
                    _ => Style::Classic,
                },
                compact: scheme == Scheme::Grove,
                ..Appearance::default()
            };
            cx.update(|w, cx| {
                this.update(cx, |h, cx| h.act(Act::Settings(Change::Apply(a)), w, cx))
                    .unwrap()
            })
            .unwrap();
            wait(cx, 120).await;
            assert_eq!(look(), a);
            let tour = locate("Take a tour");
            assert!(tour.x < locate("Search").x && locate("Search").x < locate("Shrink").x);
            engineering::capture(cx, &format!("wisp-{scheme:?}")).await;
        }
        // Exercise a live custom accent, square corners and the largest text at minimum size.
        let custom = appearance::Appearance {
            accent: Some(0xef79a0),
            corners: appearance::Corners::Square,
            leading: 180,
            ..Default::default()
        };
        cx.update(|w, cx| {
            w.resize(size(px(layout::MIN_WIDTH), px(layout::MIN_HEIGHT)));
            this.update(cx, |h, cx| {
                h.act(Act::Large, w, cx);
                h.act(Act::Settings(appearance::Change::Apply(custom)), w, cx);
            })
            .unwrap();
        })
        .unwrap();
        wait(cx, 350).await;
        engineering::capture(cx, "wisp-custom").await;
        assert!(locate("Shrink").y < px(layout::MIN_HEIGHT - layout::STUDY_BAR));
        click(cx, "Take a tour");
        wait(cx, 140).await;
        engineering::capture(cx, "wisp-minimum").await;
        assert!(locate("Next").y < px(layout::MIN_HEIGHT - layout::STUDY_BAR));
        click(cx, "Close guide");
        wait(cx, 100).await;
        assert!(!PROBE.with_borrow(|m| m.contains_key("Search")));
        cx.update(|w, cx| {
            this.update(cx, |h, cx| {
                let hidden = appearance::Appearance {
                    wisp: false,
                    ..custom
                };
                h.act(Act::Settings(appearance::Change::Apply(hidden)), w, cx)
            })
            .unwrap()
        })
        .unwrap();
        wait(cx, 150).await;
        assert!(!PROBE.with_borrow(|m| m.contains_key("Wisp")));
        settings(cx, Change::Toggle);
        settings(cx, Change::Tab(5));
        engineering::capture(cx, "guide-minimum").await;
        settings(cx, Change::Toggle);
        act(cx, Act::Go(Page::Guide));
        act(cx, Act::Chat(wisp::Choice::Start));
        engineering::capture(cx, "guide-small").await;
        this.update(cx, |h, cx| {
            h.scroll.scroll_to_bottom();
            cx.notify();
        })
        .unwrap();
        wait(cx, 150).await;
        compose(cx, "quiz me");
        display::key(cx, "enter");
        compose(cx, "hint");
        display::key(cx, "enter");
        this.update(cx, |h, _| {
            assert!(h.p.reduce_motion);
            assert_eq!(h.chat.topic, wisp::Choice::Hint(0));
        })
        .unwrap();
        engineering::capture(cx, "guide-small-chat").await;
        assert!(locate("16").y > px(layout::SHORT_HEADER));
        assert!(locate("Send").y < px(layout::MIN_HEIGHT - layout::STUDY_BAR));
        compose(cx, "16");
        display::key(cx, "enter");
        this.update(cx, |h, _| {
            assert_eq!(h.chat.topic, wisp::Choice::Answer(0, 2))
        })
        .unwrap();
        engineering::capture(cx, "guide-small-reply").await;
        std::fs::write(home().join("complete"), "wisp").unwrap();
        println!("Wisp tour, drag, orb, search and reduced motion verified");
        cx.update(|_, cx| cx.quit()).unwrap()
    })
    .detach()
}
