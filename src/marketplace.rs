//! Read-only views over the catalog and the local library. No disk or network access.
use crate::{
    Library, Module,
    registry::{Listing, Registry},
};
use semver::{Version, VersionReq};
use std::collections::HashMap;

pub use crate::market_query::{Details, FILTERS, LEVELS, Search, normalize};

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

pub struct Item<'a> {
    pub info: Details<'a>,
    pub installed: Option<&'a Module>,
    pub listing: Option<usize>,
    pub update: bool,
}
impl Item<'_> {
    pub fn official(&self) -> bool {
        self.info.official()
    }
}
/// Within each match group preserve catalog order, then show the user's local-only paths in library order.
/// Never advertise an older release or incompatible major as an automatic upgrade.
/// Final dependency and stable-ID checks still require the whole package.
pub fn browse<'a>(
    catalog: &'a Registry,
    library: &'a Library,
    search: Search<'_>,
) -> Vec<Item<'a>> {
    let text = normalize(search.text);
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
    rows.retain(|row| search.matches(&row.info, row.installed.is_some(), row.update, &text));
    if !text.is_empty() {
        rows.sort_by_key(|row| !row.info.exact(&text));
    }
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
