//! Shared marketplace fields and predicates. Hosts supply installation state.
/// The public contract shared by a listing and the package it promises.
/// Borrow strings so search doesn't clone modules or decode their assets.
#[derive(Debug, PartialEq, Eq)]
pub struct Details<'a> {
    pub id: &'a str,
    pub version: &'a str,
    pub title: &'a str,
    pub description: &'a str,
    pub category: &'a str,
    pub difficulty: &'a str,
    pub author: &'a str,
    pub license: &'a str,
    pub prerequisites: &'a [String],
    pub tags: &'a [String],
    pub minutes: u32,
}
pub const FILTERS: [&str; 6] = [
    "",
    "Installed",
    "Available",
    "Updates",
    "Official",
    "Community",
];
pub const LEVELS: [&str; 5] = ["", "Beginner", "Intermediate", "Advanced", "Mixed"];

#[derive(Default)]
pub struct Search<'a> {
    pub text: &'a str,
    pub category: &'a str,
    pub difficulty: &'a str,
    pub filter: &'a str,
}

impl Details<'_> {
    pub fn official(&self) -> bool {
        self.id.starts_with("org.hallpass.")
    }
}
impl Search<'_> {
    pub fn matches(&self, d: &Details<'_>, installed: bool, update: bool, text: &str) -> bool {
        let visible = match self.filter {
            "Installed" => installed,
            "Available" => !installed,
            "Updates" => update,
            "Official" => d.official(),
            "Community" => !d.official(),
            _ => true,
        };
        visible
            && (self.category.is_empty() || self.category == d.category)
            && (self.difficulty.is_empty() || self.difficulty == d.difficulty)
            && (text.is_empty()
                || [
                    d.id,
                    d.title,
                    d.author,
                    d.category,
                    d.description,
                    d.license,
                ]
                .into_iter()
                .chain(d.tags.iter().map(String::as_str))
                .any(|value| value.to_lowercase().contains(text)))
    }
}
