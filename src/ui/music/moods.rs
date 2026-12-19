//! Curated choices and explicitly saved device-local Spotify links.
use super::*;
use playlist::{Action, FLOW, act, small};

const PICKS: [(&str, &str, &str); 4] = [
    (FLOW, "Flow State", "Hall Pass"),
    ("37i9dQZF1DX4sWSpwq3LiO", "Peaceful Piano", "Calm · Spotify"),
    ("37i9dQZF1DWZeKCadgRdKQ", "Deep Focus", "Focus · Spotify"),
    (
        "37i9dQZF1DX8NTLI2TtZa6",
        "Intense Studying",
        "Intensity · Spotify",
    ),
];

#[derive(Deserialize, serde::Serialize, Clone)]
struct Pin {
    id: String,
    name: String,
}

#[derive(Default)]
pub(super) struct Shelf {
    pins: Vec<Pin>,
    unreadable: bool,
    pub loading: bool,
    pub removing: Option<usize>,
}

fn path() -> std::path::PathBuf {
    home().join("study-playlists.json")
}

impl Shelf {
    pub fn load() -> Self {
        let mut shelf = Self::default();
        if path().exists() {
            match crate::store::read(&path())
                .ok()
                .and_then(|data| serde_json::from_slice::<Vec<Pin>>(&data).ok())
                .filter(|pins| {
                    pins.len() <= 24
                        && pins.iter().all(|p| {
                            p.id.len() == 22
                                && p.id.bytes().all(|ch| ch.is_ascii_alphanumeric())
                                && !p.name.trim().is_empty()
                                && p.name.len() <= 400
                        })
                }) {
                Some(pins) => shelf.pins = pins,
                None => shelf.unreadable = true,
            }
        }
        shelf
    }

    pub fn index(&self, id: &str) -> Option<usize> {
        (0..PICKS.len() + self.pins.len()).find(|&i| self.item(i).is_some_and(|p| p.0 == id))
    }

    pub fn item(&self, i: usize) -> Option<(&str, &str, &str)> {
        if let Some(item) = PICKS.get(i) {
            return Some(*item);
        }
        self.pins
            .get(i - PICKS.len())
            .map(|p| (p.id.as_str(), p.name.as_str(), "Pinned on this device"))
    }

    pub fn save(&mut self, id: String, name: String) -> &'static str {
        if self.index(&id).is_some() {
            return "Already in study playlists.";
        }
        if self.pins.len() >= 24 {
            return "Unpin a playlist to make room for another.";
        }
        let mut pins = self.pins.clone();
        pins.insert(0, Pin { id, name });
        self.commit(pins, "Pinned on this device.")
    }

    pub fn remove(&mut self, i: usize) -> &'static str {
        let mut pins = self.pins.clone();
        if i < PICKS.len() || i >= PICKS.len() + pins.len() {
            return "Playlist unavailable.";
        }
        pins.remove(i - PICKS.len());
        self.removing = None;
        self.commit(pins, "Removed from Hall Pass only.")
    }

    fn commit(&mut self, pins: Vec<Pin>, message: &'static str) -> &'static str {
        if self.unreadable
            || serde_json::to_vec(&pins)
                .ok()
                .and_then(|data| atomic(&path(), &data).ok())
                .is_none()
        {
            return "Couldn’t save playlists on this device.";
        }
        self.pins = pins;
        message
    }

    fn entry(&self, cx: &Cx, i: usize) -> Div {
        let c = colors();
        let (_, name, caption) = self.item(i).unwrap();
        let pinned = i >= PICKS.len();
        let featured = i == 0;
        let level = if featured {
            Level::Selected
        } else {
            Level::Tile
        };
        let full = name.to_string();
        let details = if pinned {
            row()
                .w_full()
                .items_center()
                .gap(px(space::XXS))
                .child(icon("pin", mark::SMALL, c.accent))
                .child(txt(caption, ty::META, c.soft).min_w_0().truncate())
        } else {
            txt(caption, ty::META, c.soft).truncate()
        };
        let pick = tap(cx, format!("Browse {name}"), act(Action::Pick(i)))
            .flex()
            .items_center()
            .min_w_0()
            .flex_1()
            .gap(px(11.))
            .p(px(if viewport().height < 540. { 3. } else { 7. }))
            .rounded(px(look().corner(11.)))
            .hover(|v| v.bg(rgb(c.hover)))
            .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(full.clone()).build(w, cx))
            .child(sleeve(i))
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        txt(name.to_owned(), ty::CONTROL, c.ink)
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate(),
                    )
                    .child(details),
            )
            .when(featured, |v| {
                v.child(
                    txt("Featured", ty::LABEL, c.accent)
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex_none(),
                )
            })
            .child(icon("chevron-right", mark::SMALL, c.soft));
        material::surface(row(), level)
            .flex_none()
            .rounded(px(look().corner(12.)))
            .child(pick)
            .when(pinned, |v| {
                v.child(small(
                    cx,
                    "Unpin from Hall Pass",
                    "pin-off",
                    Action::Unpin(i),
                ))
            })
    }

    pub fn list(&self, cx: &Cx, notice: Option<&'static str>) -> Div {
        let c = colors();
        let mut list = col()
            .gap(px(7.))
            .flex_none()
            .child(
                col()
                    .gap(px(space::TINY))
                    .child(
                        row()
                            .items_center()
                            .justify_between()
                            .gap(px(space::SM))
                            .child(
                                txt("Spotify", ty::CONTROL, c.ink)
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .when(!self.loading, |v| {
                                v.child(button(cx, "Pin playlist", "pin", act(Action::Pin), false))
                            })
                            .when(self.loading, |v| {
                                v.child(txt("Reading playlist…", ty::META, c.soft))
                            }),
                    )
                    .child(txt(
                        "In Spotify, copy a public playlist link, then pin it here.",
                        ty::META,
                        c.soft,
                    )),
            )
            .when_some(notice, |v, t| {
                v.child(txt(t, ty::META, c.soft).id("pin-notice").role(Role::Status))
            })
            .when(self.unreadable, |v| {
                v.child(txt("Saved playlists couldn’t be read.", ty::META, c.soft))
            });
        for i in (PICKS.len()..PICKS.len() + self.pins.len()).chain(0..PICKS.len()) {
            list = list.child(self.entry(cx, i));
            if self.removing == Some(i) {
                list = list.child(
                    row()
                        .gap(px(space::SM))
                        .child(link(cx, "Keep", act(Action::Moods)))
                        .child(link(cx, "Remove from Hall Pass", act(Action::Unpin(i)))),
                );
            }
        }
        list
    }
}

// Etched waveforms distinguish the mixes without imitating album art.
pub(super) fn sleeve(i: usize) -> Div {
    let c = colors();
    let tile = material::surface(row(), Level::Well)
        .flex_none()
        .justify_center()
        .size(px(42.))
        .rounded(px(look().corner(8.)))
        .gap(px(2.));
    if i == 0 {
        return tile.child(
            img(cover::record())
                .size(px(40.))
                .rounded(px(look().corner(8.))),
        );
    }
    let pattern = match i {
        1 => [5, 9, 16, 21, 16, 9, 5],
        2 => [8, 21, 13, 5, 13, 21, 8],
        3 => [13, 7, 20, 10, 24, 15, 7],
        _ => [5, 13, 8, 21, 8, 13, 5],
    };
    tile.children(pattern.into_iter().enumerate().map(|(j, h)| {
        div()
            .w(px(2.))
            .h(px(h as f32))
            .rounded_full()
            .bg(rgb(mix(c.accent, c.ink, j as u32 * 12)))
    }))
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(super) fn valid(s: &str) -> bool {
    s.len() == 22 && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(super) fn playlist_id(value: &str) -> Option<String> {
    let s = value.trim();
    if let Some(id) = s.strip_prefix("spotify:playlist:") {
        return valid(id).then(|| id.to_owned());
    }
    let url = url::Url::parse(s).ok()?;
    if url.scheme() != "https"
        || url.host_str() != Some("open.spotify.com")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let parts: Vec<_> = url.path().trim_matches('/').split('/').collect();
    let id = match parts.as_slice() {
        ["playlist", id] => id,
        [prefix, "playlist", id] if prefix.starts_with("intl-") || *prefix == "embed" => id,
        _ => return None,
    };
    valid(id).then(|| id.to_string())
}
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn metadata(id: &str) -> Option<(String, String)> {
    if offline() {
        return None;
    }
    let cfg = hall_pass::http_config()
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(6)))
        .build();
    let url = format!("https://open.spotify.com/oembed?url=https://open.spotify.com/playlist/{id}");
    let bytes = ureq::Agent::new_with_config(cfg)
        .get(url)
        .call()
        .ok()?
        .body_mut()
        .with_config()
        .limit(65536)
        .read_to_vec()
        .ok()?;
    let doc: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let title = doc["title"]
        .as_str()?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (!title.is_empty()).then(|| {
        (
            title.chars().take(100).collect(),
            doc["thumbnail_url"].as_str().unwrap_or_default().to_owned(),
        )
    })
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::{PICKS, Shelf};
    #[test]
    #[ignore = "fetches public Spotify covers"]
    fn public_covers() {
        for (id, _, _) in PICKS {
            let (name, url) = super::metadata(id).expect("metadata");
            println!("{name} {url}");
            let bytes = super::super::cover::load(super::Service::Spotify, &url, "").expect("art");
            assert!(super::super::cover::decode(&bytes).is_some());
        }
    }
    #[test]
    fn curated_links_are_distinct_and_cannot_be_unpinned() {
        let mut shelf = Shelf::default();
        for (i, (id, _, _)) in PICKS.iter().enumerate() {
            assert_eq!(shelf.index(id), Some(i));
            assert_eq!(
                super::playlist_id(&format!("spotify:playlist:{id}")).as_deref(),
                Some(*id)
            );
            assert_eq!(shelf.remove(i), "Playlist unavailable.");
        }
    }
}
