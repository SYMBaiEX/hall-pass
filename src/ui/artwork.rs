//! Local vector plates, rasterized once per motif at double resolution.
//! The line work stays legible when the optional grain is disabled.
use super::*;
use resvg::{tiny_skia, usvg};
use std::{cell::RefCell, collections::HashMap, fmt::Write as _};

type Plates = HashMap<(&'static str, bool, bool), Arc<RenderImage>>;
thread_local! {static PLATES:RefCell<Plates>=RefCell::new(HashMap::new());}

pub fn subject(id: &str, width: f32) -> Div {
    let motif = emblem(id).0;
    let grain = look().texture;
    let light = look().scheme.light();
    let plate = PLATES.with_borrow_mut(|cache| {
        cache
            .entry((motif, grain, light))
            .or_insert_with(|| render(motif, grain, light))
            .clone()
    });
    div()
        .w(px(width))
        .h(px(width * 0.5))
        .flex_none()
        .child(img(plate).size_full().object_fit(ObjectFit::Contain))
}

pub fn brand(side: f32) -> Div {
    thread_local! {
        static SILVER: Arc<RenderImage> =
            raster(include_str!("../../Art/Brand/HallPass.svg"), 128, 128, false);
        static INK: Arc<RenderImage> =
            raster(include_str!("../../Art/Brand/HallPass-Ink.svg"), 128, 128, false);
    }
    let plate = if look().scheme.light() { &INK } else { &SILVER };
    div()
        .size(px(side))
        .flex_none()
        .child(img(plate.with(Arc::clone)).size_full())
}

#[cfg(not(target_family = "wasm"))]
pub fn item(index: usize, side: f32) -> Div {
    let c = colors();
    let v = row().flex_none().size(px(side)).justify_center();
    match index {
        1 => insignia::badge("package-open", 0, insignia::Finish::Emblem, side),
        3 => insignia::badge("ribbon", 0, insignia::Finish::Emblem, side),
        _ => v.rounded_full().bg(rgb(c.control_top)).child(icon(
            "user-round",
            (side * 0.53) as u16,
            c.ink,
        )),
    }
}

#[derive(Clone, Copy)]
struct Palette {
    plate_a: &'static str,
    plate_b: &'static str,
    well_a: &'static str,
    well_b: &'static str,
    wire_a: &'static str,
    wire_b: &'static str,
    wire_c: &'static str,
    muted: &'static str,
    accent_a: &'static str,
    accent_b: &'static str,
    pin_a: &'static str,
    pin_b: &'static str,
    rim_a: &'static str,
    rim_b: &'static str,
    shadow: &'static str,
}

const DARK: Palette = Palette {
    plate_a: "#202b38",
    plate_b: "#080d13",
    well_a: "#080e15",
    well_b: "#1a2835",
    wire_a: "#83a4b9",
    wire_b: "#f4fbff",
    wire_c: "#a7c9d8",
    muted: "#637789",
    accent_a: "#91f6bd",
    accent_b: "#58cdf4",
    pin_a: "#ffffff",
    pin_b: "#7eb0c3",
    rim_a: "#e5f7ff",
    rim_b: "#49667a",
    shadow: "#03060a",
};

const LIGHT: Palette = Palette {
    plate_a: "#f7fbff",
    plate_b: "#d5e1ec",
    well_a: "#ffffff",
    well_b: "#d9e5ef",
    wire_a: "#526a80",
    wire_b: "#102334",
    wire_c: "#30485e",
    muted: "#7f93a5",
    accent_a: "#078d78",
    accent_b: "#1d68c8",
    pin_a: "#102334",
    pin_b: "#60788e",
    rim_a: "#ffffff",
    rim_b: "#8fa4b6",
    shadow: "#aebfce",
};

fn palette(light: bool) -> Palette {
    if light { LIGHT } else { DARK }
}

fn drawing(motif: &str, light: bool, grain: bool) -> String {
    let finish = palette(light);
    #[cfg(target_os = "macos")]
    let finish = {
        let mut finish = finish;
        // Neutral machined metal with a different enamel inlay per subject.
        if !light {
            finish = Palette {
                plate_a: "#414142",
                plate_b: "#101011",
                well_a: "#101011",
                well_b: "#262628",
                wire_a: "#a5a5a6",
                wire_b: "#fafafa",
                wire_c: "#cccacc",
                muted: "#68686a",
                pin_b: "#98989c",
                rim_a: "#efeff1",
                rim_b: "#636366",
                shadow: "#050505",
                ..finish
            };
        }
        (finish.accent_a, finish.accent_b) = match motif {
            "globe" => ("#ffda8c", "#f4a05e"),
            "code-xml" => ("#a9efce", "#53c5a3"),
            "brain" => ("#f6b1d0", "#e57198"),
            "cpu" => ("#ffae82", "#fc8167"),
            "blocks" => ("#ffe897", "#f9b54f"),
            "atom" => ("#d8c5ff", "#ae8bf0"),
            "wand-sparkles" => ("#ffb0ef", "#ce78e7"),
            "bot" => ("#cbf785", "#8ace68"),
            _ => ("#fbfafa", "#c4c4c4"),
        };
        if light {
            finish.accent_b = "#534c45";
        }
        finish
    };
    let Palette {
        plate_a,
        plate_b,
        well_a,
        well_b,
        wire_a,
        wire_b,
        wire_c,
        muted,
        accent_a,
        accent_b,
        pin_a,
        pin_b,
        rim_a,
        rim_b,
        shadow,
    } = finish;
    let mut s = String::new();
    write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="280" height="140" viewBox="0 0 280 140">
        <defs>
        <linearGradient id="plate" x1="0" y1="0" x2="1" y2="1"><stop stop-color="{plate_a}"/><stop offset="1" stop-color="{plate_b}"/></linearGradient>
        <linearGradient id="well" x1="0" y1="0" x2=".8" y2="1"><stop stop-color="{well_a}"/><stop offset="1" stop-color="{well_b}"/></linearGradient>
        <linearGradient id="wire" x1="0" y1="0" x2=".9" y2=".65"><stop stop-color="{wire_a}"/><stop offset=".48" stop-color="{wire_b}"/><stop offset="1" stop-color="{wire_c}"/></linearGradient>
        <linearGradient id="accent" x1="0" y1="1" x2="1" y2="0"><stop stop-color="{accent_a}"/><stop offset="1" stop-color="{accent_b}"/></linearGradient>
        <linearGradient id="rim" x1="0" y1="0" x2="1" y2="1"><stop stop-color="{rim_a}" stop-opacity=".9"/><stop offset=".42" stop-color="{rim_b}" stop-opacity=".35"/><stop offset="1" stop-color="{rim_a}" stop-opacity=".55"/></linearGradient>
        <radialGradient id="pin" cx=".32" cy=".22" r=".8"><stop stop-color="{pin_a}"/><stop offset="1" stop-color="{pin_b}"/></radialGradient>
        <radialGradient id="halo" cx=".67" cy=".28" r=".82"><stop stop-color="{accent_b}" stop-opacity=".28"/><stop offset=".52" stop-color="{accent_a}" stop-opacity=".08"/><stop offset="1" stop-color="{accent_b}" stop-opacity="0"/></radialGradient>
        <clipPath id="plate-window"><rect x="2" y="2" width="276" height="136" rx="22"/></clipPath>
        </defs>
        <rect x="2" y="2" width="276" height="136" rx="22" fill="url(#plate)"/>
        <g clip-path="url(#plate-window)">
        <rect x="2" y="2" width="276" height="136" fill="url(#halo)"/>
        <path d="M-8 112C41 96 66 93 100 73M181 66c35-23 66-28 107-25" fill="none" stroke="{muted}" stroke-width="2" opacity=".34"/>
        <path d="M22 39h33q12 0 12 12t12 12M226 92v14q0 12 12 12h20" fill="none" stroke="{muted}" stroke-width="1.7" stroke-dasharray="3 6" opacity=".36"/>
        <circle cx="30" cy="39" r="3.5" fill="{muted}" opacity=".45"/><circle cx="250" cy="118" r="3.5" fill="{muted}" opacity=".45"/>"##
    )
    .unwrap();

    if grain {
        let mut seed = 29_u32;
        for _ in 0..30 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let x = 20 + (seed % 240) as i32;
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let y = 18 + (seed % 104) as i32;
            let r = 0.55 + ((seed >> 8) % 5) as f32 * 0.14;
            let opacity = 0.09 + ((seed >> 14) % 9) as f32 * 0.012;
            write!(
                s,
                r#"<circle cx="{x}" cy="{y}" r="{r:.2}" fill="{pin_a}" opacity="{opacity:.3}"/>"#
            )
            .unwrap();
        }
    }

    s.push_str(r#"<g fill="none" stroke="url(#wire)" stroke-width="4.6" stroke-linecap="round" stroke-linejoin="round">"#);
    match motif {
        "globe" => {
            s.push_str(r#"<ellipse cx="140" cy="70" rx="67" ry="21" transform="rotate(-24 140 70)" stroke="url(#accent)" stroke-width="4" opacity=".74"/><circle cx="140" cy="70" r="45" fill="url(#well)" stroke-width="5.2"/>"#);
            for rx in [14, 29] {
                write!(
                    s,
                    r#"<ellipse cx="140" cy="70" rx="{rx}" ry="45" stroke-width="2.9" opacity=".82"/>"#
                )
                .unwrap();
            }
            for y in [-27, 0, 27] {
                let dx = (2025. - (y * y) as f32).sqrt();
                write!(
                    s,
                    r#"<path d="M{} {}q{dx} 11 {} 0" stroke-width="2.8" opacity=".82"/>"#,
                    140. - dx,
                    70 + y,
                    dx * 2.
                )
                .unwrap();
            }
            s.push_str(r#"<path d="M96 91C124 104 177 99 203 61" stroke="url(#accent)" stroke-width="3.5" opacity=".92"/><circle cx="203" cy="61" r="6.5" fill="url(#accent)"/><circle cx="203" cy="61" r="11" stroke="url(#accent)" stroke-width="1.8" opacity=".32"/>"#);
        }
        "atom" => {
            s.push_str(r#"<ellipse cx="140" cy="70" rx="62" ry="21" stroke="url(#accent)" stroke-width="4.2" opacity=".9"/><ellipse cx="140" cy="70" rx="62" ry="21" transform="rotate(60 140 70)"/><ellipse cx="140" cy="70" rx="62" ry="21" transform="rotate(120 140 70)" opacity=".82"/><circle cx="140" cy="70" r="11.5" fill="url(#accent)"/><circle cx="140" cy="70" r="4" fill="url(#pin)" opacity=".9"/><circle cx="195" cy="70" r="6" fill="url(#pin)"/><circle cx="104" cy="40" r="5.5" fill="url(#accent)"/><circle cx="158" cy="111" r="5.5" fill="url(#pin)"/>"#);
        }
        "brain" => {
            s.push_str(r#"<path d="M104 83C91 74 94 53 109 47 113 32 132 27 143 36 154 24 176 30 179 46 195 50 201 69 190 81 195 96 181 110 166 105 157 117 136 115 130 103 118 106 106 97 104 83z" fill="url(#well)" stroke-width="5"/><path d="M117 70c10-13 22-3 31-14m-21 31c8-13 21-8 30-20M122 88c12 4 24 1 34-8" stroke-width="3" opacity=".82"/><circle cx="117" cy="70" r="4.7" fill="url(#accent)"/><circle cx="148" cy="56" r="4.2" fill="url(#pin)"/><circle cx="127" cy="87" r="4.4" fill="url(#pin)"/><circle cx="157" cy="80" r="4.7" fill="url(#accent)"/>"#);
        }
        "bot" => {
            s.push_str(r#"<path d="M140 22v14" stroke-width="4"/><circle cx="140" cy="18" r="5.5" fill="url(#accent)"/><path d="M99 67H85m110 0h-14" stroke-width="5.4"/><rect x="99" y="36" width="82" height="67" rx="18" fill="url(#well)" stroke-width="5.2"/><path d="M115 48h50" stroke-width="2.4" opacity=".42"/><circle cx="123" cy="67" r="6.5" fill="url(#accent)"/><circle cx="157" cy="67" r="6.5" fill="url(#accent)"/><path d="M124 86h32" stroke-width="4.2"/>"#);
        }
        "wand-sparkles" => {
            write!(
                s,
                r#"<path d="M92 105L165 37" stroke="{shadow}" stroke-width="10" opacity=".68"/>"#
            )
            .unwrap();
            s.push_str(r#"<path d="M92 105L165 37" stroke-width="5.8"/><path d="M158 44l15-15" stroke="url(#accent)" stroke-width="6"/><path d="M191 19l5.5 14 14 5.5-14 5.5-5.5 14-5.5-14-14-5.5 14-5.5z" fill="url(#accent)"/><path d="M111 35l3.5 9 9 3.5-9 3.5-3.5 9-3.5-9-9-3.5 9-3.5z" fill="url(#pin)" opacity=".95"/><path d="M102 83C119 73 133 62 148 48M119 96c12-7 24-17 34-29" stroke="url(#accent)" stroke-width="2.7" opacity=".62"/><circle cx="204" cy="76" r="3.7" fill="url(#pin)"/><circle cx="87" cy="50" r="3" fill="url(#accent)"/>"#);
        }
        "cpu" => {
            for i in 0..7 {
                let x = 109 + i * 10;
                write!(
                    s,
                    r#"<path d="M{x} 18v13m0 78v13M90 {}h11m78 0h11" stroke-width="3.5" opacity=".7"/>"#,
                    40 + i * 10
                )
                .unwrap();
            }
            s.push_str(r#"<rect x="101" y="31" width="78" height="78" rx="14" fill="url(#well)" stroke-width="5.2"/><rect x="116" y="46" width="48" height="48" rx="8" stroke="url(#accent)" stroke-width="3.6" opacity=".92"/><path d="M134 61l-10 9 10 9m22-18 10 9-10 9m-5-24-12 30" stroke="url(#accent)" stroke-width="4.7"/>"#);
        }
        "blocks" => {
            s.push_str(r#"<path d="M105 61L140 89l35-28" stroke="url(#accent)" stroke-width="3" opacity=".5"/>"#);
            for (x, y) in [(105, 61), (175, 61), (140, 89)] {
                write!(
                    s,
                    r##"<g transform="translate({x} {y})"><path d="M-31 0v24l31 17V17z" fill="url(#well)" opacity=".94"/><path d="M31 0v24L0 41V17z" fill="url(#well)" opacity=".68"/><path d="M-31 0l31-17 31 17-31 17z" fill="url(#accent)" opacity=".25"/><path d="M-31 0l31-17 31 17-31 17zM-31 0v24l31 17 31-17V0M0 17v24" stroke-width="3.4"/></g>"##
                )
                .unwrap();
            }
        }
        "code-xml" => {
            s.push_str(r#"<rect x="91" y="34" width="98" height="72" rx="15" fill="url(#well)" opacity=".76" stroke-width="4"/><path d="M114 50L86 70l28 20" stroke-width="8"/><path d="M166 50l28 20-28 20" stroke-width="8"/><path d="M149 41l-18 58" stroke="url(#accent)" stroke-width="7"/><circle cx="105" cy="43" r="3" fill="url(#accent)"/><circle cx="119" cy="43" r="3" fill="url(#pin)" opacity=".85"/>"#);
        }
        "puzzle" => {
            s.push_str(r#"<path d="M102 50h27c-2-13 20-13 18 0h27v21c13-2 13 20 0 18v21h-27c2 13-20 13-18 0h-27V89c-13 2-13-20 0-18z" fill="url(#well)" stroke-width="5"/><path d="M119 77c10-13 25-13 34-1m-31 22c8-8 20-8 28-1" stroke="url(#accent)" stroke-width="3.8" opacity=".9"/><circle cx="136" cy="87" r="4.5" fill="url(#accent)"/>"#);
        }
        _ => {
            s.push_str(r#"<circle cx="140" cy="70" r="48" fill="url(#well)" stroke-width="5.2"/><circle cx="140" cy="70" r="57" stroke="url(#accent)" stroke-width="2.3" stroke-dasharray="4 8" opacity=".55"/><path d="M140 35l9.5 23 24.5 2-18.8 15.5 6.5 24-21.7-13.5-21.7 13.5 6.5-24L106 60l24.5-2z" fill="url(#accent)"/><circle cx="140" cy="70" r="13" fill="url(#pin)" opacity=".24"/>"#);
        }
    }
    write!(
        s,
        r#"</g></g><rect x="2" y="2" width="276" height="136" rx="22" fill="none" stroke="url(#rim)" stroke-width="2.2"/><path d="M25 5h143" stroke="{rim_a}" stroke-width="1.5" opacity=".48" stroke-linecap="round"/><path d="M213 135h43" stroke="{rim_b}" stroke-width="1.3" opacity=".42" stroke-linecap="round"/></svg>"#
    )
    .unwrap();
    s
}
const CONTRAST_MARKS: usize = 700;

fn contrast_marks(image: &RenderImage, light: bool) -> usize {
    let Some(bytes) = image.as_bytes(0) else {
        return 0;
    };
    let mut marks = 0;
    for (i, p) in bytes.as_chunks::<4>().0.iter().enumerate() {
        if p[3] <= 32 {
            continue;
        }
        let (x, y) = (i % 560, i / 560);
        if !(170..410).contains(&x) || !(20..260).contains(&y) {
            continue;
        }
        let luminance = 0.2126 * p[2] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[0] as f32;
        let contrast = if light {
            luminance < 70.
        } else {
            luminance > 145.
        };
        if contrast {
            marks += 1;
        }
    }
    marks
}

fn render(motif: &str, grain: bool, light: bool) -> Arc<RenderImage> {
    let plate = raster(&drawing(motif, light, grain), 280, 140, grain);
    if contrast_marks(&plate, light) >= CONTRAST_MARKS {
        plate
    } else {
        raster(&drawing("medallion", light, grain), 280, 140, grain)
    }
}

pub(super) fn raster(svg: &str, width: u32, height: u32, grain: bool) -> Arc<RenderImage> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).expect("built-in line drawing");
    let (w, h) = (2 * width, 2 * height);
    let mut map = tiny_skia::Pixmap::new(w, h).unwrap();
    if grain {
        let mut seed = 31_u32;
        for (i, value) in map.pixels_mut().iter_mut().enumerate() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let x = (i as u32 % w) as f32 / w as f32 - 0.5;
            let y = (i as u32 / w) as f32 / h as f32 - 0.5;
            let alpha = (1. - 4. * (x * x + y * y)).max(0.).powi(2) * (10. + (seed >> 26) as f32);
            *value = tiny_skia::ColorU8::from_rgba(255, 255, 255, alpha as u8).premultiply();
        }
    }
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(2., 2.),
        &mut map.as_mut(),
    );
    let pixels = map
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.blue(), c.green(), c.red(), c.alpha()]
        })
        .collect();
    Arc::new(RenderImage::new(vec![image::Frame::new(
        image::RgbaImage::from_raw(w, h, pixels).unwrap(),
    )]))
}

#[cfg(test)]
mod tests {
    fn values(name: &str, light: bool) -> (usize, usize) {
        let image = super::render(name, false, light);
        let opaque = image
            .as_bytes(0)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] > 32)
            .count();
        (opaque, super::contrast_marks(&image, light))
    }

    #[test]
    fn offline_illustrations_render_without_texture() {
        for name in [
            "brain",
            "bot",
            "globe",
            "atom",
            "wand-sparkles",
            "cpu",
            "blocks",
            "code-xml",
            "puzzle",
            "unknown",
        ] {
            let (opaque, ..) = values(name, false);
            assert!(opaque > 60_000, "{name}: {opaque}");
        }
    }

    #[test]
    fn subject_marks_keep_a_legible_value_range_in_both_schemes() {
        for name in [
            "brain",
            "bot",
            "globe",
            "atom",
            "wand-sparkles",
            "cpu",
            "blocks",
            "code-xml",
            "puzzle",
            "unknown",
        ] {
            let (_, dark_marks) = values(name, false);
            assert!(
                dark_marks >= super::CONTRAST_MARKS,
                "dark {name}: {dark_marks}"
            );
            let (_, light_marks) = values(name, true);
            assert!(
                light_marks >= super::CONTRAST_MARKS,
                "light {name}: {light_marks}"
            );
        }
    }

    #[test]
    #[ignore = "refresh public learning path illustrations"]
    fn export_path_plates() {
        let dir = std::path::Path::new("website/orbit/paths");
        std::fs::create_dir_all(dir).unwrap();
        for motif in [
            "globe",
            "cpu",
            "code-xml",
            "brain",
            "bot",
            "wand-sparkles",
            "blocks",
            "atom",
        ] {
            std::fs::write(
                dir.join(format!("{motif}.svg")),
                super::drawing(motif, false, false),
            )
            .unwrap();
        }
    }
}

/// Still light behind the moving Guide. Keep the texture out of the animated
/// portrait buffers and cache only the two possible paper/graphite variants.
#[cfg(target_os = "macos")]
pub fn night_sky() -> Div {
    thread_local! {
        static DARK: Arc<RenderImage> = sky_plate("#fff3d7", "#adb9de");
        static LIGHT: Arc<RenderImage> = sky_plate("#6d4a2b", "#69749c");
    }
    let plate = if look().scheme.light() { &LIGHT } else { &DARK };
    div()
        .absolute()
        .inset_0()
        .child(img(plate.with(Arc::clone)).size_full())
}

#[cfg(target_os = "macos")]
fn sky_plate(star: &str, haze: &str) -> Arc<RenderImage> {
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512">
    <defs><radialGradient id="light"><stop stop-color="{haze}" stop-opacity=".27"/>
    <stop offset=".62" stop-color="{haze}" stop-opacity=".09"/>
    <stop offset="1" stop-color="{haze}" stop-opacity="0"/></radialGradient></defs>
    <circle cx="256" cy="256" r="256" fill="url(#light)"/>
    <g fill="{star}">"##
    );
    // A sparse outer field leaves the face and the moving orbit unobstructed.
    for i in 0..84 {
        let (y, x) = (i as f32 * 2.399_963).sin_cos();
        let r = (i * 71 % 132 + 122) as f32;
        let (x, y) = (256. + r * x, 256. + r * y);
        if i % 13 == 0 {
            write!(svg, r#"<path transform="translate({x} {y})" opacity=".72" d="M0 -6 Q.5 -.5 4 0 Q.5 .5 0 6 Q-.5 .5 -4 0 Q-.5 -.5 0 -6"/>"#).unwrap();
        } else {
            let radius = 0.6 + (i % 4) as f32 * 0.28;
            write!(
                svg,
                r#"<circle cx="{x}" cy="{y}" r="{radius}" opacity=".42"/>"#
            )
            .unwrap();
        }
    }
    svg.push_str("</g></svg>");
    raster(&svg, 512, 512, false)
}
