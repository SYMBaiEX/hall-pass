//! Local conversation storage. A blank chat has no id until its first message.
use super::*;
use anyhow::{Context as _, ensure};
use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Deserialize, Serialize)]
pub(super) struct Book {
    revision: u64,
    pub active: Option<u64>,
    pub threads: Vec<Thread>,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Thread {
    pub id: u64,
    pub title: String,
    pub updated: DateTime<Utc>,
    pub pinned: bool,
    #[serde(default)]
    renamed: bool,
    pub turns: Vec<Turn>,
}

const TITLE_TARGET: usize = 36;
const TITLE_LIMIT: usize = 48;
const TITLE_PHRASE_MIN: usize = 18;

fn draft_preview(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let excerpt: String = text.chars().take(140).collect();
    Some(format!(
        "Draft · {}",
        excerpt.split_whitespace().collect::<Vec<_>>().join(" ")
    ))
}

fn finish_title(chars: &[char]) -> String {
    chars
        .iter()
        .collect::<String>()
        .trim_end_matches(|c: char| {
            c.is_whitespace() || matches!(c, ',' | ';' | ':' | '—' | '–' | '.')
        })
        .into()
}

fn concise_title(text: &str) -> String {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.chars().count() <= TITLE_LIMIT {
        return normalized;
    }
    let chars: Vec<char> = normalized.chars().collect();
    for (i, c) in chars.iter().copied().enumerate().take(TITLE_LIMIT) {
        let sentence_end = chars.get(i + 1).is_none_or(|next| next.is_whitespace());
        let end = match c {
            ',' | ';' | ':' | '—' | '–' => Some(i),
            '.' if sentence_end => Some(i),
            '?' | '!' if sentence_end => Some(i + 1),
            _ => None,
        };
        if let Some(end) = end.filter(|end| *end >= TITLE_PHRASE_MIN) {
            return finish_title(&chars[..end]);
        }
    }
    let end = (TITLE_PHRASE_MIN..=TITLE_LIMIT)
        .filter(|i| chars[*i] == ' ')
        .min_by_key(|i| i.abs_diff(TITLE_TARGET))
        .unwrap_or(TITLE_TARGET);
    finish_title(&chars[..end])
}

fn title_for(first: &Turn) -> String {
    let text = match first.topic {
        LessonHint | LessonTask => first
            .reply
            .split_once(" — ")
            .map_or(&*first.question, |(title, _)| title),
        Quiz(_) => &first.reply,
        Next => first
            .reply
            .split_once('“')
            .and_then(|(_, rest)| rest.split_once('”'))
            .map_or(&*first.question, |(title, _)| title),
        _ => &first.question,
    };
    concise_title(text)
}
impl Thread {
    pub fn heading<'a>(&'a self, lesson: Option<&'a str>) -> &'a str {
        if !self.renamed
            && self.title.chars().count() > 36
            && let Some(title) = lesson
        {
            return title;
        }
        &self.title
    }

    fn preview(&self) -> String {
        let Some(last) = self.turns.last() else {
            return String::new();
        };
        let mut preview = String::new();
        for event in pulldown_cmark::Parser::new(&last.reply) {
            use pulldown_cmark::Event::*;
            match event {
                Text(t) | Code(t) => preview.extend(t.chars().take(140)),
                SoftBreak | HardBreak | End(pulldown_cmark::TagEnd::Paragraph) => preview.push(' '),
                _ => {}
            }
            if preview.len() >= 140 {
                break;
            }
        }
        preview.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn date(&self) -> String {
        let stamp = self.updated.with_timezone(&Local);
        stamp
            .format(if stamp.date_naive() == Local::now().date_naive() {
                "%H:%M"
            } else {
                "%b %-d, %Y"
            })
            .to_string()
    }
    fn search_preview(&self, query: &str, draft: &str) -> Option<String> {
        if query.is_empty() {
            return Some(draft_preview(draft).unwrap_or_else(|| self.preview()));
        }
        if let Some(hit) = excerpt(draft, query) {
            return Some(format!("Draft · {hit}"));
        }
        if self.title.to_lowercase().contains(query) {
            return Some(draft_preview(draft).unwrap_or_else(|| self.preview()));
        }
        self.turns.iter().rev().find_map(|turn| {
            excerpt(&turn.question, query)
                .map(|hit| format!("You · {hit}"))
                .or_else(|| excerpt(&turn.reply, query))
        })
    }

    #[cfg(test)]
    pub fn matches(&self, q: &str) -> bool {
        self.search_preview(q, "").is_some()
    }
}

// A byte offset in the folded string isn't necessarily a boundary in the original.
fn excerpt(text: &str, query: &str) -> Option<String> {
    let folded = text.to_lowercase();
    let at = folded.find(query)?;
    let mut offset = 0;
    let start = text
        .chars()
        .take_while(|ch| {
            offset += ch.to_lowercase().map(char::len_utf8).sum::<usize>();
            offset <= at
        })
        .count()
        .saturating_sub(16);
    let mut chars = text.chars().skip(start);
    let snippet: String = chars.by_ref().take(140).collect();
    let snippet = snippet.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(format!(
        "{}{}{}",
        if start > 0 { "…" } else { "" },
        snippet,
        if chars.next().is_some() { "…" } else { "" }
    ))
}
impl Book {
    pub fn current(&self) -> Option<&Thread> {
        self.threads.iter().find(|t| Some(t.id) == self.active)
    }
    pub fn turns(&self) -> &[Turn] {
        self.current().map_or(&[], |t| &t.turns)
    }
    fn start(&mut self, id: u64, turns: Vec<Turn>, updated: DateTime<Utc>) {
        self.active = Some(id);
        self.threads.insert(
            0,
            Thread {
                id,
                title: title_for(&turns[0]),
                turns,
                pinned: false,
                renamed: false,
                updated,
            },
        );
    }
    #[cfg(not(target_family = "wasm"))]
    pub fn read(path: &Path) -> anyhow::Result<Self> {
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        let data = hall_pass::read(path)?;
        let book = if data.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'[') {
            let mut b = Self::default();
            let turns: Vec<Turn> = serde_json::from_slice(&data)?;
            if !turns.is_empty() {
                b.start(1, turns, path.metadata()?.modified()?.into());
                b.revision = 1;
            }
            b
        } else {
            serde_json::from_slice(&data)?
        };
        Self::validated(book)
    }
    pub(super) fn validated(book: Self) -> anyhow::Result<Self> {
        let mut seen = std::collections::HashSet::new();
        for t in &book.threads {
            ensure!(
                t.id > 0
                    && t.id <= book.revision
                    && seen.insert(t.id)
                    && !t.turns.is_empty()
                    && t.turns.iter().all(Turn::valid),
                "Invalid conversation"
            );
        }
        ensure!(
            book.active.is_none_or(|id| seen.contains(&id)),
            "Missing conversation"
        );
        Ok(book)
    }
    // Apply edits to a separate copy so a failed write never loses the
    // current thread or shows a message that hasn't actually been saved.
    #[cfg(not(target_family = "wasm"))]
    pub fn commit(&mut self, path: &Path, change: Edit) -> anyhow::Result<()> {
        let b = self.edited(Self::read(path)?, change)?;
        let bytes = serde_json::to_vec(&b)?;
        ensure!(bytes.len() <= 16 * 1024 * 1024, "Chat file full");
        atomic(path, &bytes)?;
        *self = b;
        Ok(())
    }
    pub(super) fn edited(&self, mut b: Self, change: Edit) -> anyhow::Result<Self> {
        ensure!(
            b.revision == self.revision && b.active == self.active,
            "Chat history changed"
        );
        b.revision = b.revision.checked_add(1).context("Too many edits")?;
        match change {
            Edit::Send(mut turn) => {
                turn.sent_at = Some(Utc::now());
                if let Some(id) = b.active {
                    let i = b
                        .threads
                        .iter()
                        .position(|t| t.id == id)
                        .context("Missing chat")?;
                    let mut t = b.threads.remove(i);
                    // Replace a greeting with the first study topic, but never
                    // change a title the learner has set.
                    if !t.renamed
                        && matches!(t.turns[0].topic, Hello | CheckIn | Introduce)
                        && t.title == title_for(&t.turns[0])
                        && !matches!(turn.topic, Hello | CheckIn | Introduce | Thanks)
                    {
                        t.title = title_for(&turn);
                    }
                    t.turns.push(turn);
                    t.updated = Utc::now();
                    b.threads.insert(0, t);
                } else {
                    b.start(b.revision, vec![turn], Utc::now());
                }
            }
            Edit::Open(id) => {
                ensure!(
                    id.is_none_or(|id| b.threads.iter().any(|t| t.id == id)),
                    "Missing chat"
                );
                b.active = id;
            }
            Edit::Pin(id) => {
                let t = b
                    .threads
                    .iter_mut()
                    .find(|t| t.id == id)
                    .context("Missing chat")?;
                t.pinned = !t.pinned;
            }
            Edit::Rename(id, title) => {
                let t = b
                    .threads
                    .iter_mut()
                    .find(|t| t.id == id)
                    .context("Missing chat")?;
                t.title = title;
                t.renamed = true;
            }
            Edit::Delete(id) => {
                b.threads.retain(|t| t.id != id);
                if b.active == Some(id) {
                    b.active = None;
                }
            }
        }
        Ok(b)
    }
}
pub(super) enum Edit {
    Send(Turn),
    Open(Option<u64>),
    Pin(u64),
    Rename(u64, String),
    Delete(u64),
}

thread_local! {
    static ROW_FOCUS: std::cell::RefCell<std::collections::HashMap<u64, gpui::FocusHandle>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

fn row_focus(key: u64, cx: &Cx) -> gpui::FocusHandle {
    ROW_FOCUS.with(|rows| {
        rows.borrow_mut()
            .entry(key)
            .or_insert_with(|| cx.focus_handle())
            .clone()
    })
}

fn escape_cancels_delete(cx: &Cx, control: Stateful<Div>) -> Stateful<Div> {
    control.on_key_down(cx.listener(move |s, e: &KeyDownEvent, w, cx| {
        if e.keystroke.key == "escape" && !e.keystroke.modifiers.modified() && !e.is_held {
            cx.stop_propagation();
            w.prevent_default();
            s.act(Act::Chat(History), w, cx);
        }
    }))
}

impl Chat {
    fn resume_unsent(&self) -> Choice {
        if self.book.active.is_none() {
            BackToChat
        } else {
            NewChat
        }
    }

    fn draft_for<'a>(&'a self, id: Character, key: Option<u64>, composer: &'a str) -> &'a str {
        if self.book.active == key {
            composer
        } else {
            self.drafts.get(&(id, key)).map_or("", String::as_str)
        }
    }

    #[cfg(target_os = "macos")]
    pub(super) fn first_hit(&self, id: Character, cx: &Cx) -> Option<Choice> {
        let query = self.search.read(cx).value().trim().to_lowercase();
        if self.library != Some(History) || query.is_empty() {
            return None;
        }
        let composer = self.composer.read(cx).value();
        if excerpt(self.draft_for(id, None, &composer), &query).is_some() {
            return Some(self.resume_unsent());
        }
        [true, false].into_iter().find_map(|pinned| {
            self.book
                .threads
                .iter()
                .find(|t| {
                    t.pinned == pinned
                        && t.search_preview(&query, self.draft_for(id, Some(t.id), &composer))
                            .is_some()
                })
                .map(|t| OpenChat(t.id))
        })
    }

    pub(super) fn manage(&mut self, choice: Choice, id: Character, w: &mut Window, cx: &mut Cx) {
        let mut mode = Some(History);
        let before = self.library;
        match choice {
            History => {
                if self.library.is_none() {
                    self.search.update(cx, |s, cx| s.set_value("", w, cx));
                    self.list_scroll = ScrollHandle::new();
                }
                if !matches!(before, Some(DeleteChat(_))) {
                    self.search.update(cx, |s, cx| s.focus(w, cx));
                }
            }
            BackToChat => {
                mode = None;
                self.composer.update(cx, |s, cx| s.focus(w, cx));
            }
            Earlier => {
                // Child zero is the spacer. Keep the previous first exchange
                // at the top, accounting for the disappearing paging button.
                let earlier = self.book.turns().len().saturating_sub(self.visible);
                let added = earlier.min(50);
                self.visible += added;
                self.scroll
                    .scroll_to_top_of_item(1 + usize::from(earlier > added) + added);
                return;
            }
            RenameChat(key) => {
                let Some(t) = self.book.threads.iter().find(|t| t.id == key) else {
                    return;
                };
                self.rename.update(cx, |s, cx| {
                    s.set_value(t.title.clone(), w, cx);
                    s.focus(w, cx);
                });
                mode = Some(choice);
            }
            DeleteChat(_) => {
                mode = Some(choice);
                let focus = self.rename.read(cx).focus_handle(cx);
                w.focus(&focus, cx);
            }
            SaveTitle => {
                let Some(RenameChat(key)) = self.library else {
                    return;
                };
                let value = self.rename.read(cx).value();
                let title = value.trim();
                if title.is_empty()
                    || title.chars().count() > 80
                    || title.chars().any(char::is_control)
                {
                    self.error = Some("Use 1 to 80 characters for the chat title.");
                    return;
                }
                if !self.commit(id, Edit::Rename(key, title.into())) {
                    return;
                }
                self.search.update(cx, |s, cx| s.set_value("", w, cx));
            }
            PinChat(key) => {
                if !self.commit(id, Edit::Pin(key)) {
                    return;
                }
            }
            NewChat | OpenChat(_) | ConfirmDelete => {
                let old = self.book.active;
                let edit = match choice {
                    OpenChat(key) => Edit::Open(Some(key)),
                    ConfirmDelete => {
                        let Some(DeleteChat(key)) = self.library else {
                            return;
                        };
                        Edit::Delete(key)
                    }
                    _ => Edit::Open(None),
                };
                if !self.commit(id, edit) {
                    return;
                }
                if old != self.book.active {
                    let value = self.composer.read(cx).value();
                    if !value.is_empty() && choice != ConfirmDelete {
                        self.drafts.insert((id, old), value.to_string());
                    }
                    let draft = self
                        .drafts
                        .remove(&(id, self.book.active))
                        .unwrap_or_default();
                    self.composer.update(cx, |s, cx| s.set_value(draft, w, cx));
                    self.reset_thread();
                }
                if let Some(DeleteChat(key)) = before
                    && choice == ConfirmDelete
                {
                    self.drafts.remove(&(id, Some(key)));
                }
                if choice != ConfirmDelete {
                    mode = None;
                    self.composer.update(cx, |s, cx| s.focus(w, cx));
                }
            }
            _ => return,
        }
        self.library = mode;
        self.error = None;
        if let Some(DeleteChat(key)) = before {
            if choice == ConfirmDelete {
                ROW_FOCUS.with(|rows| rows.borrow_mut().remove(&key));
                self.search.update(cx, |s, cx| s.focus(w, cx));
            } else if choice == History {
                let query = self.search.read(cx).value().trim().to_lowercase();
                if self.book.threads.iter().any(|t| {
                    t.id == key
                        && t.search_preview(
                            &query,
                            self.draft_for(id, Some(key), &self.composer.read(cx).value()),
                        )
                        .is_some()
                }) {
                    let focus = row_focus(key, cx);
                    w.focus(&focus, cx);
                } else {
                    self.search.update(cx, |s, cx| s.focus(w, cx));
                }
            }
        }
    }

    pub(super) fn tool(
        &self,
        cx: &Cx,
        label: &'static str,
        symbol: &str,
        choice: Choice,
    ) -> Stateful<Div> {
        let c = colors();
        let destructive = matches!(choice, DeleteChat(_));
        let button = key_tap(cx, label, Act::Chat(choice))
            .flex()
            .items_center()
            .justify_center()
            .size(px(32.))
            .rounded_full()
            .flex_none()
            .hover(|v| {
                v.bg(rgb(if destructive {
                    mix(c.panel, c.red, 14)
                } else {
                    c.hover
                }))
            })
            .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(label).build(w, cx))
            .child(icon(
                symbol,
                mark::LARGE,
                if destructive {
                    c.red
                } else if matches!(choice, PinChat(_)) && label == "Unpin" {
                    c.accent
                } else {
                    c.soft
                },
            ));
        #[cfg(feature = "visual-tests")]
        let button = smoke::companion::probe(button, label);
        button
    }

    pub(super) fn library_view(&self, id: Character, mode: Choice, cx: &Cx) -> Div {
        let c = colors();
        let button = |label: &'static str, symbol: &str, choice, primary| {
            let b = key_button(cx, label, symbol, Act::Chat(choice), primary);
            #[cfg(feature = "visual-tests")]
            let b = smoke::companion::probe(b, label);
            b
        };
        let destructive_button = |label: &'static str, symbol: &str, choice| {
            let c = colors();
            let round =
                pills() || (!look().flat() && look().corners != appearance::Corners::Square);
            let b = key_tap(cx, label, Act::Chat(choice))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .gap(px(space::XS))
                .h(px(layout::CALL_TO_ACTION))
                .px(px(layout::PRIMARY_INSET))
                .when(round, |v| v.rounded_full())
                .when(!round, |v| v.rounded(px(look().corner(radius::CONTROL))))
                .border_1()
                .border_color(rgb(mix(c.panel, c.red, 58)))
                .bg(grad(mix(c.panel, c.red, 12), mix(c.panel, c.red, 18)))
                .shadow(material::contact())
                .hover(move |h| {
                    h.bg(grad(mix(c.panel, c.red, 18), mix(c.panel, c.red, 24)))
                        .border_color(rgb(c.red))
                })
                .active(move |h| {
                    h.bg(grad(mix(c.panel, c.red, 24), mix(c.panel, c.red, 18)))
                        .opacity(1.)
                        .shadow(vec![])
                })
                .child(icon(symbol, mark::SMALL, c.red))
                .child(
                    txt(label, ty::CONTROL, c.red).font_weight(if look().modern() {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::BOLD
                    }),
                );
            let b = escape_cancels_delete(cx, b);
            #[cfg(feature = "visual-tests")]
            let b = smoke::companion::probe(b, label);
            b
        };
        let pane = col().size_full().min_h_0().flex_1().gap(px(space::SM));
        if let RenameChat(key) = mode
            && self.book.threads.iter().any(|t| t.id == key)
        {
            return pane
                .justify_center()
                .child(title("Rename chat", ty::ROW_TITLE))
                .child(Input::new(&self.rename).aria_label("Chat title"))
                .child(
                    row()
                        .gap(px(space::XS))
                        .child(button("Cancel", "", History, false))
                        .child(button("Save", "check", SaveTitle, true)),
                );
        }
        let query = self.search.read(cx).value().trim().to_lowercase();
        let composer = self.composer.read(cx).value();
        let mut list = col()
            .min_h_0()
            .flex_1()
            .id("guide-library")
            .overflow_y_scroll()
            .track_scroll(&self.list_scroll)
            .pr(px(space::XS));
        let mut count = 0;
        // A first message has no stored thread yet. NewChat restores its composer.
        let unsent = self.draft_for(id, None, &composer);
        let preview = if query.is_empty() {
            draft_preview(unsent)
        } else {
            excerpt(unsent, &query).map(|hit| format!("Draft · {hit}"))
        };
        if let Some(preview) = preview {
            list = list.child(
                key_tap(cx, "Resume unsent message", Act::Chat(self.resume_unsent()))
                    .flex()
                    .flex_col()
                    .flex_none()
                    .min_w_0()
                    .p(px(space::SM))
                    .rounded(px(look().corner(radius::CARD)))
                    .bg(rgb(c.panel))
                    .hover(|v| v.bg(rgb(c.hover)))
                    .child(
                        txt("Resume unsent message", ty::BODY, c.ink)
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(txt(preview, ty::CONTROL, c.accent).truncate()),
            );
            count += 1;
        }
        for pinned in [true, false] {
            let mut first = true;
            for t in self.book.threads.iter().filter(|t| t.pinned == pinned) {
                let draft = self.draft_for(id, Some(t.id), &composer);
                let Some(preview) = t.search_preview(&query, draft) else {
                    continue;
                };
                if first {
                    list = list.child(
                        txt(if pinned { "Pinned" } else { "Recent" }, ty::CONTROL, c.ink)
                            .font_weight(FontWeight::SEMIBOLD)
                            .py(px(space::XS))
                            .flex_none(),
                    );
                    first = false;
                }
                let current = self.book.active == Some(t.id);
                let deleting = matches!(mode, DeleteChat(key) if key == t.id);
                let has_draft = !draft.trim().is_empty();
                let showing_draft = has_draft && preview.starts_with("Draft · ");
                let label = if has_draft {
                    format!("Open {}, unsent draft", t.title)
                } else {
                    format!("Open {}", t.title)
                };
                let open = key_tap(cx, label, Act::Chat(OpenChat(t.id)))
                    .track_focus(&row_focus(t.id, cx))
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .aria_selected(current)
                    .gap(px(space::TINY))
                    .py(px(space::SM))
                    .focus(move |v| {
                        v.shadow(vec![gpui::BoxShadow {
                            color: rgb(c.accent).into(),
                            offset: gpui::point(px(0.), px(0.)),
                            blur_radius: px(0.),
                            spread_radius: px(2.),
                            inset: true,
                        }])
                    })
                    .child(
                        txt(t.title.clone(), ty::BODY, c.ink)
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        txt(
                            preview,
                            ty::CONTROL,
                            if showing_draft { c.accent } else { c.soft },
                        )
                        .truncate(),
                    )
                    .child(
                        row()
                            .gap(px(space::XXS))
                            .when(has_draft && !showing_draft, |v| {
                                v.child(txt("Draft", ty::LABEL, c.accent))
                            })
                            .when(current, |v| {
                                v.child(
                                    txt("Current", ty::LABEL, c.accent)
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                            })
                            .child(
                                txt(
                                    format!("{}  ·  {} messages", t.date(), t.turns.len() * 2),
                                    ty::LABEL,
                                    c.soft,
                                )
                                .min_w_0()
                                .truncate(),
                            ),
                    );
                #[cfg(feature = "visual-tests")]
                let open = smoke::companion::probe(open, "Open conversation");
                let delete = self.tool(cx, "Delete chat", "trash", DeleteChat(t.id));
                let thread_row = if deleting {
                    let cancel_focus = self
                        .rename
                        .read(cx)
                        .focus_handle(cx)
                        .tab_index(0)
                        .tab_stop(true);
                    col()
                        .flex_none()
                        .rounded(px(look().corner(radius::CARD)))
                        .border_1()
                        .border_color(rgb(mix(c.panel, c.red, 46)))
                        .bg(grad(mix(c.panel, c.red, 5), mix(c.panel, c.red, 9)))
                        .shadow(material::contact())
                        .p(px(space::MD))
                        .gap(px(space::SM))
                        .child(
                            row()
                                .items_start()
                                .gap(px(space::SM))
                                .child(
                                    col()
                                        .flex_none()
                                        .size(px(36.))
                                        .items_center()
                                        .justify_center()
                                        .rounded_full()
                                        .bg(rgb(mix(c.panel, c.red, 16)))
                                        .child(icon("trash", mark::LARGE, c.red)),
                                )
                                .child(
                                    col()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(space::XXS))
                                        .child(
                                            txt("Delete this chat?", ty::ROW_TITLE, c.ink)
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                        .child(
                                            txt(t.title.clone(), ty::BODY, c.ink)
                                                .truncate()
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                        .child(
                                            txt(
                                                format!(
                                                    "{} messages · updated {}",
                                                    t.turns.len() * 2,
                                                    t.date()
                                                ),
                                                ty::LABEL,
                                                c.soft,
                                            )
                                            .truncate(),
                                        )
                                        .child(
                                            txt(
                                                if has_draft {
                                                    "This permanently removes the conversation and its unsent draft from this device."
                                                } else {
                                                    "This permanently removes the conversation from this device."
                                                },
                                                ty::META,
                                                c.soft,
                                            )
                                            .pt(px(space::XXS)),
                                        ),
                                ),
                        )
                        .child(
                            row()
                                .items_center()
                                .justify_end()
                                .gap(px(space::XS))
                                .child(escape_cancels_delete(
                                    cx,
                                    button("Cancel", "", History, true)
                                        .track_focus(&cancel_focus)
                                        .focus(move |v| {
                                            v.shadow(vec![gpui::BoxShadow {
                                                color: rgb(c.accent).into(),
                                                offset: gpui::point(px(0.), px(0.)),
                                                blur_radius: px(0.),
                                                spread_radius: px(2.),
                                                inset: false,
                                            }])
                                        }),
                                ))
                                .child(destructive_button("Delete", "trash", ConfirmDelete)),
                        )
                } else {
                    row()
                        .px(px(space::XS))
                        .flex_none()
                        .rounded(px(look().corner(radius::CARD)))
                        .when(current, |v| v.bg(rgb(c.selected)))
                        .hover(|v| v.bg(rgb(c.hover)))
                        .child(open)
                        .child(self.tool(
                            cx,
                            if pinned { "Unpin" } else { "Pin" },
                            if pinned { "pin-off" } else { "pin" },
                            PinChat(t.id),
                        ))
                        .child(self.tool(cx, "Rename", "pencil", RenameChat(t.id)))
                        .child(delete)
                };
                list = list.child(thread_row);
                count += 1;
            }
        }
        if count == 0 {
            list = list.child(
                txt(
                    if query.is_empty() {
                        "Send a message to save your first chat."
                    } else {
                        "No matching conversations."
                    },
                    ty::BODY,
                    c.soft,
                )
                .py(px(space::MD)),
            );
        }
        pane.child(
            row()
                .gap(px(space::XS))
                .child(self.tool(cx, "Back to chat", "arrow-left", BackToChat))
                .child(
                    txt(
                        format!("Chats with {}", self.name(id)),
                        ty::ROW_TITLE,
                        c.ink,
                    )
                    .font_weight(FontWeight::SEMIBOLD)
                    .min_w_0()
                    .flex_1()
                    .truncate(),
                )
                .child(button("New chat", "plus", NewChat, false)),
        )
        .child(
            Input::new(&self.search)
                .cleanable(true)
                .aria_label("Search conversations and drafts"),
        )
        .child(list.vertical_scrollbar(&self.list_scroll))
    }
}

#[cfg(test)]
mod tests {
    use super::{Book, Choice::*, Edit, Turn, atomic, title_for};
    fn exchange(i: usize) -> Turn {
        Turn {
            provider: None,
            offers: vec![],
            sent_at: None,
            question: format!("Study {i}"),
            reply: format!("Reply {i}"),
            topic: Quiz(1),
            lesson: None,
        }
    }

    #[test]
    fn draft_previews_keep_history_to_one_line() {
        assert_eq!(super::draft_preview("  \n\t"), None);
        assert_eq!(
            super::draft_preview("  Explain\n  **this**  ").as_deref(),
            Some("Draft · Explain **this**")
        );
        assert_eq!(
            super::draft_preview(&"é".repeat(141)),
            Some(format!("Draft · {}", "é".repeat(140)))
        );
    }

    #[test]
    fn generated_titles_use_concise_meaningful_phrases() {
        let mut quiz = exchange(0);
        quiz.question = "Quiz me".into();
        quiz.reply = "A number doubles three times, starting at 2. What do you get?".into();
        assert_eq!(title_for(&quiz), "A number doubles three times");
        quiz.reply = "A long branching sequence of algebraic steps carefully guides the learner through factoring quadratic equations".into();
        assert_eq!(title_for(&quiz), "A long branching sequence of algebraic");
        let mut lesson = exchange(0);
        lesson.topic = LessonHint;
        lesson.reply = "Variables — Use a name to store a value and use it again later.".into();
        assert_eq!(title_for(&lesson), "Variables");
        let mut next = exchange(0);
        next.topic = Next;
        next.question = "What should I study next?".into();
        next.reply =
            "You are ready for a new shape. My pick is “Arithmetic as a Model of Change”.".into();
        assert_eq!(title_for(&next), "Arithmetic as a Model of Change");
    }
    #[test]
    fn renaming_keeps_automatic_titles_fixed() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("guide-chat.json");
        let mut book = Book::default();
        let mut hello = exchange(0);
        hello.topic = Hello;
        hello.question = "Hi Wisp!".into();
        book.commit(&path, Edit::Send(hello)).unwrap();
        let mut quiz = exchange(1);
        quiz.question = "Quiz me".into();
        quiz.reply = "A number doubles three times, starting at 2. What do you get?".into();
        book.commit(&path, Edit::Send(quiz)).unwrap();
        let id = book.active.unwrap();
        assert_eq!(
            book.current().unwrap().title,
            "A number doubles three times"
        );
        book.commit(&path, Edit::Rename(id, "Night shift".into()))
            .unwrap();
        book.commit(&path, Edit::Send(exchange(2))).unwrap();
        assert_eq!(book.current().unwrap().title, "Night shift");
    }
    #[test]
    fn suggestions_and_times_stay_with_their_reply() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("guide-chat.json");
        let mut book = Book::default();
        let mut first = exchange(1);
        first.topic = AgentReply;
        first.offers.push(super::dialogue::Offer {
            kind: "page".into(),
            value: "study plan".into(),
        });
        book.commit(&path, Edit::Send(first)).unwrap();
        book.commit(&path, Edit::Send(exchange(2))).unwrap();
        let restored = Book::read(&path).unwrap();
        assert_eq!(restored.turns()[0].offers[0].value, "study plan");
        assert!(restored.turns()[0].sent_at.is_some());
        assert!(restored.turns()[1].offers.is_empty());
    }
    #[test]
    fn recommendations_supply_context_and_plain_previews_after_restart() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("chat.json");
        let mut first = exchange(0);
        first.topic = AgentReply;
        first.reply = "**Try** a `variable`.\n\nNext line.".into();
        first.offers.push(super::dialogue::Offer {
            kind: "lesson".into(),
            value: "variables".into(),
        });
        Book::default().commit(&path, Edit::Send(first)).unwrap();
        let book = Book::read(&path).unwrap();
        assert_eq!(
            book.current().unwrap().preview(),
            "Try a variable. Next line."
        );
        let mut turn = book.turns()[0].clone();
        assert_eq!(turn.focus_lesson(), Some("variables"));
        turn.offers.push(super::dialogue::Offer {
            kind: "lesson".into(),
            value: "types".into(),
        });
        assert_eq!(turn.focus_lesson(), None);
        turn.lesson = Some("original".into());
        assert_eq!(turn.focus_lesson(), Some("original"));
    }
    #[test]
    fn migrate_and_resume_separate_conversations() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("guide-chat.json");
        let legacy = serde_json::to_vec(&[exchange(0)]).unwrap();
        atomic(&path, &legacy).unwrap();
        let mut book = Book::read(&path).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), legacy);
        let first = book.active.unwrap();
        book.commit(&path, Edit::Open(None)).unwrap();
        book.commit(&path, Edit::Open(None)).unwrap();
        assert_eq!(book.threads.len(), 1);
        for i in 1..=60 {
            book.commit(&path, Edit::Send(exchange(i))).unwrap();
        }
        let second = book.active.unwrap();
        assert_ne!(first, second);
        book.commit(&path, Edit::Rename(second, "Night shift".into()))
            .unwrap();
        book.commit(&path, Edit::Pin(second)).unwrap();
        book.commit(&path, Edit::Open(Some(first))).unwrap();
        let mut book = Book::read(&path).unwrap();
        assert_eq!(book.turns()[0].question, "Study 0");
        book.commit(&path, Edit::Delete(first)).unwrap();
        assert_eq!(book.active, None);
        book.commit(&path, Edit::Open(Some(second))).unwrap();
        let chat = book.current().unwrap();
        assert!(
            chat.pinned
                && chat.matches("night")
                && chat.matches("reply 60")
                && chat.matches("study 1")
        );
        assert!(!chat.matches("study 0"));
        assert_eq!(chat.turns.len(), 60);
        assert_eq!(chat.turns.last().unwrap().topic, Quiz(1));
    }

    #[test]
    fn preserve_unreadable_or_changed_history() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("guide-chat.json");
        let mut stale = Book::default();
        Book::default()
            .commit(&path, Edit::Send(exchange(1)))
            .unwrap();
        assert!(stale.commit(&path, Edit::Send(exchange(2))).is_err());
        assert_eq!(Book::read(&path).unwrap().turns()[0].question, "Study 1");
        for topic in [History, DeleteChat(2), Quiz(999), Answer(0, 123)] {
            let data = serde_json::to_vec(&[Turn {
                topic,
                ..exchange(0)
            }])
            .unwrap();
            atomic(&path, &data).unwrap();
            assert!(stale.commit(&path, Edit::Open(None)).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), data);
        }
    }
}
