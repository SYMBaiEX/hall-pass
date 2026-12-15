//! Read-only views over the catalog and the local library. No disk or network access.
use crate::{
    Library, Module,
    registry::{Listing, Registry},
};
use semver::{Version, VersionReq};
use std::collections::HashMap;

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
macro_rules! impl_details {
    ($model:ty) => {
        impl $model {
            pub fn details(&self) -> Details<'_> {
                Details {
                    id: &self.id,
                    version: &self.version,
                    title: &self.title,
                    description: &self.description,
                    category: &self.category,
                    difficulty: &self.difficulty,
                    author: &self.author,
                    license: &self.license,
                    prerequisites: &self.prerequisites,
                    tags: &self.tags,
                    minutes: self.minutes,
                }
            }
        }
    };
}
impl_details!(Module);
impl_details!(Listing);

pub const FILTERS: [&str; 6] = [
    "",
    "Installed",
    "Available",
    "Updates",
    "Official",
    "Community",
];
pub const LEVELS: [&str; 5] = ["", "Beginner", "Intermediate", "Advanced", "Mixed"];

pub struct Item<'a> {
    pub info: Details<'a>,
    pub installed: Option<&'a Module>,
    pub listing: Option<usize>,
    pub update: bool,
}
impl Item<'_> {
    pub fn official(&self) -> bool {
        self.info.id.starts_with("org.hallpass.")
    }
}
#[derive(Default)]
pub struct Search<'a> {
    pub text: &'a str,
    pub category: &'a str,
    pub difficulty: &'a str,
    pub filter: &'a str,
}

/// Preserve catalog order, then show the user's local-only paths in library order.
/// Never advertise an older release or incompatible major as an automatic upgrade.
/// Final dependency and stable-ID checks still require the whole package.
pub fn browse<'a>(
    catalog: &'a Registry,
    library: &'a Library,
    search: Search<'_>,
) -> Vec<Item<'a>> {
    let text = search.text.trim().to_lowercase();
    let mut local = library
        .modules
        .iter()
        .map(|m| (m.id.as_str(), m))
        .collect::<HashMap<_, _>>();
    let mut rows = Vec::with_capacity(catalog.entries.len() + local.len());
    for (index, listing) in catalog.entries.iter().enumerate() {
        let installed = local.remove(listing.id.as_str());
        let update = installed.is_some_and(|m| can_upgrade(&m.version, &listing.version));
        let info = match installed {
            Some(m) if !update => m.details(),
            _ => listing.details(),
        };
        rows.push(Item {
            info,
            installed,
            listing: Some(index),
            update,
        });
    }
    for m in &library.modules {
        if local.contains_key(m.id.as_str()) {
            rows.push(Item {
                info: m.details(),
                installed: Some(m),
                listing: None,
                update: false,
            });
        }
    }
    rows.retain(|row| {
        let d = &row.info;
        let visible = match search.filter {
            "Installed" => row.installed.is_some(),
            "Available" => row.installed.is_none(),
            "Updates" => row.update,
            "Official" => row.official(),
            "Community" => !row.official(),
            _ => true,
        };
        visible
            && (search.category.is_empty() || search.category == d.category)
            && (search.difficulty.is_empty() || search.difficulty == d.difficulty)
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
                .any(|value| value.to_lowercase().contains(&text)))
    });
    rows
}

pub(crate) fn can_upgrade(current: &str, candidate: &str) -> bool {
    let (Ok(a), Ok(b), Ok(req)) = (
        Version::parse(current),
        Version::parse(candidate),
        VersionReq::parse(&format!("^{current}")),
    ) else {
        return false;
    };
    a.cmp_precedence(&b).is_lt() && req.matches(&b)
}
