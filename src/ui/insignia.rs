//! Nine medal families and related profile emblems. Each fits a shared 100-unit die. The metal,
//! number of facets and hallmark change with the tier, independently of XP.
use super::*;
use std::{cell::RefCell, collections::HashMap, fmt::Write};

const SIDE: u32 = 100;
const METALS: [(&str, &str, &str); 5] = [
    ("ffe2be", "d7925a", "743713"),
    ("ffffff", "c7d5e3", "535f79"),
    ("fff6cb", "ffc450", "a75213"),
    ("edffff", "7ddaff", "3959a4"),
    ("fff3ff", "c295ff", "6633aa"),
];
const DIES: [&str; 5] = [
    "M50 4Q95 6 95 48Q95 90 50 97Q5 90 5 48Q5 6 50 4Z",
    "M50 3L89 19L92 49Q89 79 50 97Q11 79 8 49L11 19Z",
    "M50 2L91 25V74L50 98L9 74V25Z",
    "M50 1L80 15L98 50L80 85L50 99L20 85L2 50L20 15Z",
    "M50 1L68 11L86 12L89 31L99 50L89 69L86 88L68 89L50 99L32 89L14 88L11 69L1 50L11 31L14 12L32 11Z",
];

// Silhouettes, recessed cuts and polished ridges are separate paths so that
// the artwork is still clear on an unearned medal with no enamel color.
fn crest(
    symbol: &str,
    tier: usize,
) -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
) {
    match symbol {
        "graduation-cap" => (
            "9aeaff",
            "3675df",
            "M8 23Q31 19 50 32Q69 19 92 23V80Q68 75 50 88Q32 75 8 80Z",
            "M50 34V84M18 41Q31 39 41 46M18 54Q31 52 41 59M59 46Q70 39 82 41M59 59Q70 52 82 54",
            "M8 23Q31 19 50 32Q69 19 92 23M50 6L54 15L64 18L54 21L50 30L46 21L36 18L46 15Z",
        ),
        "flame" => (
            "ffd48c",
            "f45928",
            "M45 6Q68 17 66 43Q76 38 77 25C100 60 81 93 50 93C20 93 5 67 19 39Q21 51 30 54C24 32 51 27 45 6Z",
            "M42 79Q27 63 49 44Q49 54 56 58Q61 59 65 51Q73 73 56 81",
            "M43 86Q34 71 50 60Q50 68 58 70Q63 82 53 87",
        ),
        "code-xml" => (
            "ddbcff",
            "8756ec",
            "M9 19L74 9L92 24V78L23 91L9 78Z",
            "M10 22L24 35L90 24M24 35V88",
            "M37 46L49 55L37 68M58 65L77 62M26 24L40 22",
        ),
        "package-open" => (
            "ffe48d",
            "da8323",
            "M8 40Q8 17 27 17H73Q92 17 92 40V80L81 88H19L8 80Z",
            "M9 49H91M26 20V84M74 20V84M44 44H56V59H44Z",
            "M13 35Q14 22 27 22H71M48 67H52",
        ),
        "compass" => (
            "a4f3ff",
            "2793c4",
            "M49 5L61 33L87 13L70 42L96 52L63 60L51 95L41 67L12 87L29 58L4 48L37 40Z",
            "M84 16L57 57L16 84L43 43Z",
            "M50 50L82 18M50 50L43 43L16 84",
        ),
        "hammer" => (
            "b9e8ff",
            "5183e1",
            "M50 6L91 28V72L50 95L9 72V28Z",
            "M10 29L50 51L90 29M50 51V93M10 52L50 74L90 52M30 18L71 40V61M70 18L30 40V61",
            "M12 27L50 7L88 27M50 51L89 29",
        ),
        "xp" => (
            "fff1ac",
            "ed9a29",
            "M56 6L20 54L45 55L33 93L82 38L57 37L71 6Z",
            "M45 55L59 49L38 84",
            "M25 50L57 9H67M60 40L76 41",
        ),
        "crown" => (
            "fff398",
            "f29d2a",
            "M8 26L32 45L50 10L68 45L92 26L80 81L50 90L20 81Z",
            "M20 68Q50 80 80 68M50 41L58 52L50 63L42 52Z",
            "M12 30L33 49L50 15L67 49L88 30",
        ),
        "calendar-days" => (
            "ffbada",
            "c14488",
            "M17 12H76L85 21V86L25 93L17 85Z",
            "M31 16V89M13 30H24M13 48H24M13 66H24M43 34H69M43 47H60",
            "M41 73L50 63L58 70L76 48M24 13H74",
        ),
        "book-check" => (
            "d6c8ff",
            "735ce5",
            "M15 12H85V23H77Q77 38 58 50Q77 62 77 77H85V88H15V77H23Q23 62 42 50Q23 38 23 23H15Z",
            "M22 23H78M22 77H78M36 33L50 45L64 33Z",
            "M34 73L50 61L66 73M20 15H80",
        ),
        "trophy" => (
            "fff09b",
            "dd8422",
            "M24 12H76V20H94Q94 54 69 54Q64 63 57 65V75L77 81V90H23V81L43 75V65Q35 62 31 54Q6 54 6 20H24Z",
            "M24 18Q24 45 31 54M76 18Q76 45 69 54M28 82H72M40 63Q50 67 60 63",
            "M31 20H67M34 29Q34 44 42 50M84 28L82 35",
        ),
        "ribbon" => (
            "aeeaff",
            "5765dc",
            "M24 52L14 90L33 82L43 95L50 65L57 95L67 82L86 90L76 52Q89 31 74 16Q50 -3 26 16Q11 31 24 52Z",
            "M24 52Q50 81 76 52M28 36A22 22 0 1 1 72 36A22 22 0 1 1 28 36",
            "M39 36L47 44L62 29M25 77L29 66M75 77L71 66",
        ),
        "shield" => (
            METALS[tier].0,
            METALS[tier].1,
            "M50 6L90 19V45Q89 75 50 95Q11 75 10 45V19Z",
            "M20 27L50 17L80 27V44Q79 67 50 83Q21 67 20 44ZM43 32L32 64M68 32L57 64M38 48H62",
            "M15 21L50 10L84 21",
        ),
        _ => unreachable!("every award has an emblem"),
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub enum Finish {
    Emblem,
    Earned,
    Next,
    Locked,
}
use Finish::*;
type Stamp = (&'static str, usize, Finish);
thread_local! {static CACHE:RefCell<HashMap<Stamp,Arc<RenderImage>>>=RefCell::new(HashMap::new());}

fn draw(symbol: &str, tier: usize, state: Finish) -> String {
    let (mut hi, mut lo, shape, cuts, shine) = crest(symbol, tier);
    let (mut top, mut mid, mut base) = METALS[tier];
    if state == Locked {
        (top, mid, base) = ("aaaeb6", "555962", "24252a");
    }
    if matches!(state, Locked | Next) {
        (hi, lo) = (top, mid);
    }
    let mut s = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100" viewBox="0 0 100 100">
        <defs>
        <linearGradient id="rim" x1=".1" x2=".7" y2="1">
          <stop stop-color="#{mid}"/><stop offset=".24" stop-color="#{top}"/><stop offset=".51" stop-color="#{base}"/>
          <stop offset=".77" stop-color="#{mid}"/><stop offset="1" stop-color="#{top}"/>
        </linearGradient>
        <radialGradient id="well" cx=".4" cy=".24" r=".78"><stop stop-color="#{base}"/><stop offset="1" stop-color="#16161c"/></radialGradient>
        <linearGradient id="face" x1=".35" x2=".6" y2="1"><stop stop-color="#{hi}"/><stop offset="1" stop-color="#{lo}"/></linearGradient>
        </defs>"##
    );
    if state != Emblem {
        let die = DIES[tier];
        write!(s,r##"<path d="{die}" fill="url(#rim)" stroke="#080910" stroke-width="2"/>
        <path d="{die}" fill="url(#well)" stroke="#17171a" stroke-width="3" transform="translate(6 6) scale(.88)"/>
        <path d="{die}" fill="#0c0e14" fill-opacity=".5" stroke="#{mid}" stroke-width="1.6" transform="translate(9 9) scale(.82)"/>"##).unwrap();
        for i in 0..=tier {
            let x = 50 + i * 7 - tier * 7;
            write!(s, r##"<path d="M{x} 76l3 3-3 3-3-3Z" fill="#{top}"/>"##).unwrap();
        }
        s.push_str(r#"<g transform="translate(19 15) scale(.62)">"#);
    } else {
        s.push_str(r#"<g transform="translate(3 2) scale(.94)">"#);
    }
    write!(s,r##"<g stroke-linecap="round" stroke-linejoin="round">
      <path d="{shape}" fill="#10131c" stroke="#141620" stroke-width="9" transform="translate(0 3)"/>
      <path d="{shape}" fill="#{lo}" stroke="#{lo}" stroke-width="4" transform="translate(0 4)"/>
      <path d="{shape}" fill="url(#face)" stroke="#{hi}" stroke-width="3"/>
      <path d="{cuts}" stroke="#101120" stroke-opacity=".72" stroke-width="5" fill="none"/>
      <path d="{shine}" stroke="#fff" stroke-opacity=".9" stroke-width="5" fill="none"/>
      </g></g></svg>"##).unwrap();
    s
}

#[cfg(not(target_family = "wasm"))]
pub fn league(p: &Profile, side: u16) -> Div {
    badge("shield", p.league_index(), Emblem, f32::from(side))
}

pub fn badge(symbol: &'static str, tier: usize, state: Finish, side: f32) -> Div {
    let stamp = CACHE.with_borrow_mut(|cache| {
        cache
            .entry((symbol, tier, state))
            .or_insert_with(|| artwork::raster(&draw(symbol, tier, state), SIDE, SIDE, false))
            .clone()
    });
    div()
        .flex_none()
        .size(px(side))
        .child(img(stamp).size_full())
}

/// Print a reference sheet from the same vector paths as the live collection.
#[cfg(feature = "visual-tests")]
pub fn collection_sheet() {
    use resvg::{tiny_skia, usvg};
    let tracks = hall_pass::achievements::Achievements::from_profile(&Profile::default()).tracks;
    let pitch = SIDE + 12;
    let mut image = tiny_skia::Pixmap::new(
        2 * pitch * tracks.len() as u32,
        2 * pitch * METALS.len() as u32,
    )
    .unwrap();
    image.fill(tiny_skia::Color::from_rgba8(18, 18, 18, 255));
    for (x, track) in tracks.iter().enumerate() {
        for y in 0..METALS.len() {
            let svg = draw(track.symbol, y, Earned);
            let vector = usvg::Tree::from_str(&svg, &usvg::Options::default()).unwrap();
            let tx = |i| (2 * pitch * i as u32 + 12) as f32;
            let transform = tiny_skia::Transform::from_scale(2., 2.).post_translate(tx(x), tx(y));
            resvg::render(&vector, transform, &mut image.as_mut());
        }
    }
    image.save_png(home().join("medals.png")).unwrap();
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use super::{Finish, Profile, SIDE, artwork, draw};
    #[test]
    fn all_medals_have_distinct_artwork() {
        let mut seen = std::collections::HashSet::new();
        for track in hall_pass::achievements::Achievements::from_profile(&Profile::default()).tracks
        {
            for tier in 0..track.tiers().len() {
                let svg = draw(track.symbol, tier, Finish::Earned);
                assert!(seen.insert(svg.clone()));
                artwork::raster(&svg, SIDE, SIDE, false);
            }
        }
        assert_eq!(seen.len(), 45);
        for symbol in ["trophy", "ribbon", "shield"] {
            for tier in 0..if symbol == "shield" { 4 } else { 1 } {
                let svg = draw(symbol, tier, Finish::Emblem);
                assert!(seen.insert(svg.clone()));
                artwork::raster(&svg, SIDE, SIDE, false);
            }
        }
    }
}
