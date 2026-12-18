use super::*;

const SEARCH_TRIGGER: f32 = 190.;

fn sidebar_label(expanded: bool) -> &'static str {
    if expanded {
        "Collapse sidebar"
    } else {
        "Expand sidebar"
    }
}

// The original sheet is RGB with a navy matte. Mask only the connected
// outer field at load time so the eyes and dark outlines stay opaque.
pub(super) fn sprites() -> Arc<RenderImage> {
    let mut decoder =
        png::Decoder::new(std::io::Cursor::new(include_bytes!("../../Art/items.png")))
            .read_info()
            .expect("sprite sheet");
    let mut pixels = vec![0; decoder.output_buffer_size().unwrap()];
    let info = decoder.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgb);
    let w = info.width as usize;
    let mut bgra: Vec<_> = pixels
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| [p[2], p[1], p[0], 255])
        .collect();
    let mut edge = vec![0];
    while let Some(i) = edge.pop() {
        let [b, g, r, a] = bgra[i];
        if a == 0 || r > 23 || g > 26 || !(14..=42).contains(&b) {
            continue;
        }
        bgra[i][3] = 0;
        if i >= w {
            edge.push(i - w)
        }
        if i + w < bgra.len() {
            edge.push(i + w)
        }
        if !i.is_multiple_of(w) {
            edge.push(i - 1)
        }
        if !(i + 1).is_multiple_of(w) {
            edge.push(i + 1)
        }
    }
    let sheet = image::RgbaImage::from_raw(info.width, info.height, bgra.into_flattened()).unwrap();
    Arc::new(RenderImage::new(vec![image::Frame::new(sheet)]))
}
pub fn stone() -> Arc<Image> {
    // Value noise at three scales, with fine grain and faint mineral seams.
    fn noise(x: f64, y: f64) -> f64 {
        let lattice = |a: i64, b: i64| {
            let mut k = a.wrapping_mul(31657477) ^ b.wrapping_mul(104729);
            k = (k ^ (k >> 13)).wrapping_mul(97407343);
            ((k ^ (k >> 16)) & 65535) as f64 / 65535. - 0.5
        };
        let (a, b) = (x.floor() as i64, y.floor() as i64);
        let f = |z: f64| z * z * (3. - 2. * z);
        let (t, u) = (f(x - x.floor()), f(y - y.floor()));
        let line = |r| lattice(a, r) * (1. - t) + lattice(a + 1, r) * t;
        line(b) * (1. - u) + line(b + 1) * u
    }
    let (w, h) = (1152, 768);
    let mut bytes = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let (x, y) = (x as f64, y as f64);
            let a = noise(x / 132., y / 142.);
            let b = noise(x / 31., y / 32.);
            let c = noise(x / 4., y / 4.);
            let seam = (a + b * 0.21 + c * 0.05).abs();
            let v = 4. * a + 2. * b + 1.3 * c + 3. * noise(x, y) + y / 200.
                - (1. - seam * 55.).max(0.) * 4.;
            let shade = if v > 0. { 255 } else { 0 };
            bytes.extend([
                shade,
                shade,
                shade,
                (effect::STONE_INTENSITY * v.abs()) as u8,
            ]);
        }
    }
    let mut out = vec![];
    {
        let mut enc = png::Encoder::new(&mut out, w as _, h as _);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .unwrap()
            .write_image_data(&bytes)
            .unwrap();
    }
    Arc::new(Image::from_bytes(ImageFormat::Png, out))
}
impl Hall {
    pub fn item(&self, n: usize, s: f32) -> Div {
        if look().modern() {
            return artwork::item(n, s);
        }
        let side = 1.18 * s;
        div()
            .relative()
            .flex_none()
            .size(px(s))
            .overflow_hidden()
            .rounded_full()
            .child(
                img(self.sprite.clone())
                    .absolute()
                    .size(px(side * 2.))
                    .left(px(-side * (n % 2) as f32 - 0.09 * s))
                    .top(px(-side * (n / 2) as f32 - 0.09 * s)),
            )
    }
    pub fn header(&self, cx: &Cx, wide: bool) -> Div {
        let xp = self.p.xp();
        let width = viewport().width;
        let condensed = width < layout::DESKTOP;
        let compact = width < 700.;
        let wordmark = width >= layout::MIN_WIDTH;
        let show_xp = look().xp_bar && width >= 740.;
        let search_expanded = width >= layout::DESKTOP;
        let shortcut = if cfg!(target_os = "macos") {
            "⌘K"
        } else {
            "Ctrl K"
        };
        let hall = cx.entity();
        let expanded = self.sidebar.expanded();
        let label = sidebar_label(expanded);
        let el = row()
            .h(px(viewport().header()))
            .flex_none()
            .pl(px(if cfg!(target_os = "macos") {
                layout::NAV_MAC_INSET
            } else {
                look().space(space::XL)
            }))
            .pr(px(if condensed {
                space::MD
            } else {
                look().space(space::XL)
            }))
            .gap(px(if condensed {
                space::SM
            } else if wide {
                layout::NAV_GAP
            } else {
                layout::NAV_COMPACT_GAP
            }))
            .bg(material::fill(Level::Frame))
            .border_b_1()
            .border_color(rgb(colors().edge))
            .window_control_area(WindowControlArea::Drag)
            .child(
                row()
                    .gap(px(space::TINY))
                    .flex_none()
                    .child(
                        tap(cx, label, Act::ToggleSidebar)
                            .relative()
                            .child(self.landmarks.mark(wisp::Stop::Sidebar))
                            .track_focus(&self.sidebar.toggle)
                            .aria_expanded(expanded)
                            .aria_keyshortcuts(if cfg!(target_os = "macos") {
                                "Meta+Alt+S"
                            } else {
                                "Control+Alt+S"
                            })
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(layout::ACTION))
                            .rounded(px(look().corner(radius::CONTROL)))
                            .hover(|v| v.bg(rgb(colors().hover)))
                            .tooltip(move |w, cx| {
                                let label = sidebar_label(hall.read(cx).sidebar.expanded());
                                gpui_component::tooltip::Tooltip::new(format!(
                                    "{label}   {}",
                                    if cfg!(target_os = "macos") {
                                        "⌥⌘S"
                                    } else {
                                        "Ctrl Alt S"
                                    }
                                ))
                                .build(w, cx)
                            })
                            .child(icon("panel-left", mark::LARGE, colors().soft)),
                    )
                    .child(
                        tap(cx, "Find in Hall Pass", Act::Finder)
                            .relative()
                            .child(self.landmarks.mark(wisp::Stop::Search))
                            .aria_keyshortcuts(if cfg!(target_os = "macos") {
                                "Meta+K"
                            } else {
                                "Control+K"
                            })
                            .flex()
                            .flex_none()
                            .h(px(layout::ACTION))
                            .items_center()
                            .gap(px(if search_expanded {
                                space::XS
                            } else {
                                space::SM
                            }))
                            .when(search_expanded, |v| {
                                v.w(px(SEARCH_TRIGGER))
                                    .px(px(space::SM))
                                    .border_1()
                                    .border_color(rgb(colors().edge))
                                    .bg(material::fill(Level::Well))
                            })
                            .when(!search_expanded, |v| {
                                v.min_w(px(layout::ACTION)).justify_center()
                            })
                            .rounded(px(look().corner(radius::CONTROL)))
                            .hover(|v| {
                                v.bg(rgb(colors().hover))
                                    .border_color(rgb(colors().selected_edge))
                            })
                            .tooltip(move |w, cx| {
                                gpui_component::tooltip::Tooltip::new(format!(
                                    "Find in Hall Pass  {shortcut}"
                                ))
                                .build(w, cx)
                            })
                            .child(icon(
                                "search",
                                if search_expanded {
                                    mark::MEDIUM
                                } else {
                                    mark::LARGE
                                },
                                colors().soft,
                            ))
                            .when(search_expanded, |v| {
                                v.child(txt("Search", ty::CONTROL, colors().soft))
                                    .child(div().flex_1())
                                    .child(
                                        div()
                                            .flex()
                                            .flex_none()
                                            .items_center()
                                            .justify_center()
                                            .h(px(20.))
                                            .min_w(px(28.))
                                            .px(px(space::XXS))
                                            .rounded(px(look().corner(radius::CHIP)))
                                            .border_1()
                                            .border_color(rgb(colors().edge))
                                            .bg(rgb(colors().panel))
                                            .child(txt(shortcut, ty::LABEL, colors().soft)),
                                    )
                            }),
                    ),
            )
            .child(
                tap(cx, "Hall Pass home", Act::Go(Page::Home))
                    .flex()
                    .items_center()
                    .gap(px(space::XS))
                    .child(artwork::brand(mark::BRAND))
                    .when(wordmark, |logo| {
                        logo.child(
                            title(
                                "Hall Pass",
                                if wide {
                                    ty::SECTION
                                } else if compact {
                                    ty::SMALL_TITLE
                                } else {
                                    ty::CARD_TITLE
                                },
                            )
                            .text_color(rgb(colors().brand)),
                        )
                    }),
            );
        el.child(div().flex_1())
            .when(
                !self.trail.is_empty()
                    && !matches!(
                        self.page,
                        Page::Map(_) | Page::Syllabus(..) | Page::Study(_)
                    ),
                |v| {
                    v.child(
                        tap(cx, "Go back", Act::Back)
                            .size(px(layout::ACTION))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(look().corner(radius::CONTROL)))
                            .hover(|v| v.bg(rgb(colors().hover)))
                            .tooltip(|w, cx| {
                                gpui_component::tooltip::Tooltip::new(
                                    if cfg!(target_os = "macos") {
                                        "Back  ⌘["
                                    } else {
                                        "Back  Alt ←"
                                    },
                                )
                                .build(w, cx)
                            })
                            .child(icon("arrow-left", mark::LARGE, colors().soft)),
                    )
                },
            )
            .child(
                tap(cx, "Settings", Act::Settings(appearance::Change::Toggle))
                    .relative()
                    .child(self.landmarks.mark(wisp::Stop::Settings))
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(layout::ACTION))
                    .rounded(px(look().corner(radius::CONTROL)))
                    .hover(|s| s.bg(rgb(colors().hover)))
                    .child(icon("settings", mark::LARGE, colors().soft)),
            )
            .child(
                tap(cx, "View your profile", Act::Go(Page::Profile))
                    .flex()
                    .items_center()
                    .gap(px(space::SM))
                    .when(show_xp, |v| {
                        v.child(
                            col()
                                .flex_none()
                                .gap(px(space::TINY))
                                .w(px(layout::NAV_PROGRESS + 2. * space::SM))
                                .min_h(px(mark::USER))
                                .justify_center()
                                .px(px(space::SM))
                                .py(px(space::TINY))
                                .rounded(px(look().corner(radius::CHIP)))
                                .when(pills(), |v| v.rounded_full())
                                .border_1()
                                .border_color(rgb(colors().control_edge))
                                .bg(material::fill(Level::Well))
                                .child(
                                    row()
                                        .justify_between()
                                        .child(
                                            txt(
                                                format!("Lv. {}", self.p.level()),
                                                ty::META,
                                                colors().ink,
                                            )
                                            .font_weight(FontWeight::BOLD),
                                        )
                                        .child(txt(format!("{xp} XP"), ty::META, colors().xp())),
                                )
                                .child(level_bar(
                                    xp % XP_PER_LEVEL,
                                    XP_PER_LEVEL,
                                    self.p.reduce_motion || cx.reduce_motion(),
                                )),
                        )
                    })
                    .child(
                        div()
                            .border_1()
                            .border_color(rgb(if self.page == Page::Profile {
                                colors().accent
                            } else {
                                colors().selected_edge
                            }))
                            .rounded_full()
                            .child(self.item(0, if compact { 34. } else { mark::USER })),
                    ),
            )
    }
}
