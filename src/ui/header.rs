//! Native windows supply platform shortcuts, landmarks and window controls.
//! Cloud supplies its guide. Both share header geometry, artwork and progress.
use super::*;
use achievements::XP_PER_LEVEL;
use material::Level;

const SEARCH_TRIGGER: f32 = 190.;

pub(super) fn avatar_side() -> f32 {
    if cfg!(target_os = "macos") || viewport().width < 700. {
        34.
    } else {
        mark::USER
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn initials_avatar(name: &str, side: f32) -> Div {
    let initials: String = name
        .split_whitespace()
        .take(2)
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .take(2)
        .collect();
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(side))
        .rounded_full()
        .bg(rgb(colors().control_top))
        .child(
            txt(
                if initials.is_empty() {
                    "H".into()
                } else {
                    initials
                },
                (side * 0.42) as u16,
                colors().ink,
            )
            .font_weight(FontWeight::SEMIBOLD),
        )
}

pub(super) struct Header {
    pub toggle: Stateful<Div>,
    pub search: Stateful<Div>,
    pub shortcut: Option<&'static str>,
    pub home: Act,
    pub accessory: Option<AnyElement>,
    pub settings: Stateful<Div>,
    pub profile: Act,
    pub profile_active: bool,
    pub avatar: AnyElement,
    pub xp: usize,
    pub reduced_motion: bool,
}
impl Header {
    pub(super) fn render(self, cx: &Cx) -> Div {
        if viewport().editing_landscape() {
            return div().hidden();
        }
        let native_mac = cfg!(target_os = "macos");
        let (leading_accessory, trailing_accessory) = if native_mac {
            (self.accessory, None)
        } else {
            (None, self.accessory)
        };
        let xp = self.xp;
        let wide = viewport().width > layout::WIDE;
        let width = viewport().width;
        let condensed = width < layout::DESKTOP;
        let compact = width < 700.;
        let wordmark = width >= layout::MIN_WIDTH;
        let show_xp = look().xp_bar && width >= 740.;
        let search_expanded = width >= layout::DESKTOP;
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
            .gap(px(if native_mac {
                if condensed { space::XS } else { space::MD }
            } else if condensed {
                space::SM
            } else if wide {
                layout::NAV_GAP
            } else {
                layout::NAV_COMPACT_GAP
            }))
            .bg(material::fill(Level::Frame))
            .border_b_1()
            .border_color(rgb(colors().edge))
            .child(
                row()
                    .gap(px(space::TINY))
                    .flex_none()
                    .child(
                        self.toggle
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(layout::ACTION))
                            .rounded(px(look().corner(radius::CONTROL)))
                            .hover(|v| v.bg(rgb(colors().hover)))
                            .child(icon("panel-left", mark::LARGE, colors().soft)),
                    )
                    .child(
                        self.search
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
                                v.w(px(if native_mac { 170. } else { SEARCH_TRIGGER }))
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
                                    .when_some(self.shortcut, |v, shortcut| {
                                        v.child(
                                            div()
                                                .flex()
                                                .flex_none()
                                                .items_center()
                                                .justify_center()
                                                .h(px(20.))
                                                .min_w(px(28.))
                                                .px(px(space::XXS))
                                                .when(!native_mac, |v| {
                                                    v.rounded(px(look().corner(radius::CHIP)))
                                                        .border_1()
                                                        .border_color(rgb(colors().edge))
                                                        .bg(rgb(colors().panel))
                                                })
                                                .child(txt(shortcut, ty::LABEL, colors().soft)),
                                        )
                                    })
                            }),
                    ),
            )
            .child(
                tap(cx, "Hall Pass home", self.home)
                    .flex()
                    .items_center()
                    .gap(px(space::XS))
                    .when(native_mac, |v| v.flex_none().min_h(px(layout::ACTION)))
                    .child(artwork::brand(if native_mac { 29. } else { mark::BRAND }))
                    .when(wordmark, |logo| {
                        logo.child(
                            title(
                                "Hall Pass",
                                if native_mac {
                                    ty::SMALL_TITLE
                                } else if wide {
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
            )
            .children(leading_accessory);
        el.child(div().flex_1())
            .children(trailing_accessory)
            .child(
                self.settings
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(layout::ACTION))
                    .rounded(px(look().corner(radius::CONTROL)))
                    .hover(|s| s.bg(rgb(colors().hover)))
                    .child(icon("settings", mark::LARGE, colors().soft)),
            )
            .child(
                tap(cx, "View your profile", self.profile)
                    .flex()
                    .items_center()
                    .gap(px(space::SM))
                    .when(native_mac, |v| {
                        v.rounded(px(look().corner(radius::CONTROL)))
                            .hover(|h| h.bg(rgb(colors().hover)))
                    })
                    .when(show_xp, |v| {
                        v.child(
                            col()
                                .flex_none()
                                .gap(px(space::TINY))
                                .w(px(if native_mac {
                                    layout::NAV_PROGRESS
                                } else {
                                    layout::NAV_PROGRESS + 2. * space::SM
                                }))
                                .min_h(px(mark::USER))
                                .justify_center()
                                .py(px(space::TINY))
                                .when(!native_mac, |v| {
                                    v.px(px(space::SM))
                                        .rounded(px(look().corner(radius::CHIP)))
                                        .when(pills(), |v| v.rounded_full())
                                        .border_1()
                                        .border_color(rgb(colors().control_edge))
                                        .bg(material::fill(Level::Well))
                                })
                                .child(
                                    row()
                                        .justify_between()
                                        .child(
                                            txt(
                                                format!("Lv. {}", achievements::level_for_xp(xp)),
                                                ty::META,
                                                colors().ink,
                                            )
                                            .font_weight(if native_mac {
                                                FontWeight::MEDIUM
                                            } else {
                                                FontWeight::BOLD
                                            }),
                                        )
                                        .child(txt(format!("{xp} XP"), ty::META, colors().xp())),
                                )
                                .child(level_bar(
                                    xp % XP_PER_LEVEL,
                                    XP_PER_LEVEL,
                                    self.reduced_motion,
                                )),
                        )
                    })
                    .child(
                        div()
                            .border_1()
                            .border_color(rgba(0))
                            .when(self.profile_active || !native_mac, |v| {
                                v.border_color(rgb(if self.profile_active {
                                    colors().accent
                                } else {
                                    colors().selected_edge
                                }))
                            })
                            .rounded_full()
                            .child(self.avatar),
                    ),
            )
    }
}
