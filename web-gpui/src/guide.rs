// The same geometry, clothing and expression rig as the Mac Guide. Rasterize
// still poses only when motion is disabled or the browser lacks worker rendering.
use super::*;
#[path = "../../src/ui/wisp/crew.rs"]
mod crew;
#[path = "../../src/ui/wisp/render.rs"]
mod render;
#[path = "../../src/ui/wisp/rig.rs"]
mod rig;
pub use crew::{Character, Crew};
use rig::{Emotion, Rig, V};
use std::cell::RefCell;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = hpGuideEnabled)]
    fn enabled() -> bool;
    #[wasm_bindgen(js_name = hpGuideSpeak)]
    pub fn speak(text: &str);
    #[wasm_bindgen(js_name = hpGuidePrime)]
    pub fn prime();
    #[wasm_bindgen(js_name = hpGuideStopSpeech)]
    pub fn stop_speech();
    #[wasm_bindgen(js_name = hpGuideMuted)]
    fn muted() -> bool;
    #[wasm_bindgen(js_name = hpGuideToggleSound)]
    pub fn toggle_sound();
    #[wasm_bindgen(js_name = hpGuideFrame)]
    pub fn begin_frame(covered: bool);
    #[wasm_bindgen(js_name = hpGuidePaint)]
    fn paint(id: usize, tint: u32, cue: u32, x: f32, y: f32, side: f32, top: f32, bottom: f32);
}

fn voice_control(cx: &Cx) -> Stateful<Div> {
    let label = if muted() {
        "Unmute voice"
    } else {
        "Mute voice"
    };
    chip(cx, label, false, Act::Nav(Nav::ToggleVoice))
}

#[derive(Default)]
pub struct Guide {
    pub crew: Crew,
    pub topic: usize,
    portrait: RefCell<Option<(Crew, usize, Arc<RenderImage>)>>,
}
impl Guide {
    pub fn restore(&mut self, progress: &serde_json::Value) {
        self.crew = serde_json::from_value::<Crew>(progress["crew"].clone())
            .ok()
            .filter(|crew| crew.valid())
            .unwrap_or_default()
    }
    pub(super) fn portrait(&self) -> Arc<RenderImage> {
        let mut cache = self.portrait.borrow_mut();
        if let Some((crew, topic, image)) = cache.as_ref()
            && (*crew, *topic) == (self.crew, self.topic)
        {
            return image.clone();
        }
        let mut rig = Rig::default();
        rig.simulate_cape = self.crew.selected == Character::Wisp;
        let mood = match self.topic {
            1 => Emotion::Celebrating,
            2 => Emotion::Curious,
            _ => Emotion::Greeting,
        };
        for tick in 0..52 {
            rig.cue = (mood, tick as f32 / 120.);
            rig.advance(1. / 120., V::default(), V(0.45, -0.15, 0.), false, false)
        }
        const SIDE: usize = 448;
        let mut renderer = render::Renderer::default();
        renderer.crew = self.crew;
        let pixels = renderer.draw(&rig, SIDE, 0xb8cff1);
        let image = Arc::new(RenderImage::new(vec![image::Frame::new(
            image::RgbaImage::from_raw(SIDE as u32, SIDE as u32, pixels).unwrap(),
        )]));
        *cache = Some((self.crew, self.topic, image.clone()));
        image
    }
    // GPUI owns layout, scroll clipping and hit testing. Publish just the visible
    // square to the browser. No per-frame GPUI notification or texture upload.
    pub fn actor(&self, side: f32, cue: u32) -> AnyElement {
        if !enabled() {
            return img(self.portrait()).size(px(side)).into_any_element();
        }
        let crew = self.crew;
        canvas(
            |_, _, _| (),
            move |b, _, window, _| {
                let mask = window.content_mask().bounds;
                paint(
                    crew.selected as usize,
                    crew.dye().map_or(0, |color| color + 1),
                    cue,
                    b.left().into(),
                    b.top().into(),
                    b.size.width.into(),
                    mask.top().into(),
                    mask.bottom().into(),
                )
            },
        )
        .size(px(side))
        .into_any_element()
    }
    pub fn show(&self, cx: &Cx, reply: Div) -> Div {
        let size = (viewport().inner() * 0.42).clamp(165., 375.);
        let narrow = viewport().inner() < 740.;
        let primary = self.crew.selected;
        let portrait = self.actor(size, [0, 3, 1].get(self.topic).copied().unwrap_or(0));
        let left = col()
            .items_center()
            .justify_center()
            .when(!narrow, |v| v.flex_1())
            .child(portrait)
            .child(title(primary.name(), ty::SECTION))
            .child(link(
                cx,
                "Customize guide",
                Act::Nav(Nav::To(Page::Settings)),
            ))
            .child(voice_control(cx));
        div()
            .flex()
            .when(narrow, |v| v.flex_col())
            .items_center()
            .gap(px(space::LG))
            .child(left)
            .child(
                col()
                    .when(!narrow, |v| v.flex_1())
                    .when(narrow, |v| v.w_full())
                    .min_w_0()
                    .gap(px(18.))
                    .child(
                        row().flex_wrap().gap(px(6.)).children(
                            ["Study next", "My progress", "Explore"]
                                .into_iter()
                                .enumerate()
                                .map(|(i, label)| {
                                    chip(cx, label, i == self.topic, Act::Nav(Nav::Topic(i)))
                                }),
                        ),
                    )
                    .child(reply),
            )
    }
    pub fn preferences(&self, cx: &Cx) -> Div {
        let c = colors();
        let selected = self.crew.selected;
        row()
            .when(viewport().inner() < 570., |r| r.flex_col())
            .gap(px(14.))
            .child(self.actor(148., 0))
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(12.))
                    .child(
                        row()
                            .flex_wrap()
                            .gap(px(6.))
                            .children(Character::ALL.iter().map(|&ch| {
                                chip(
                                    cx,
                                    ch.name(),
                                    selected == ch,
                                    Act::Nav(Nav::Crew(self.crew.pick(ch))),
                                )
                            })),
                    )
                    .child(
                        row()
                            .gap(px(10.))
                            .flex_wrap()
                            .child(txt(selected.part(), ty::BODY, c.soft))
                            .children(
                                [
                                    (None, "Original"),
                                    (Some(0x8859c7), "Violet"),
                                    (Some(0x26887c), "Teal"),
                                    (Some(0xd26340), "Ember"),
                                    (Some(0x4176cb), "Blue"),
                                ]
                                .map(|(color, label)| {
                                    let active = color == self.crew.dye();
                                    tap(cx, label, Act::Nav(Nav::Crew(self.crew.dyed(color))))
                                        .aria_selected(active)
                                        .size(px(32.))
                                        .p(px(4.))
                                        .rounded_full()
                                        .border_1()
                                        .border_color(rgb(if active { c.ink } else { c.edge }))
                                        .child(
                                            div()
                                                .size_full()
                                                .rounded_full()
                                                .bg(rgb(color.unwrap_or(selected.original()))),
                                        )
                                }),
                            )
                            .child(voice_control(cx)),
                    ),
            )
    }
}
