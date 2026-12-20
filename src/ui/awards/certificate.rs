//! One engraving for the earned PDF, its Mac preview, and the website sample.
use anyhow::{Context, Result, ensure};
use chrono::NaiveDate;
use resvg::tiny_skia;
use svg2pdf::usvg;

const ART: &str = include_str!("../../../Art/Brand/Certificate.svg");

// Substitute only the contents of text nodes, never an attribute or a URL.
fn set_text(svg: &mut String, id: &str, value: &str) -> Result<()> {
    let start = svg
        .find(&format!("<text id=\"{id}\""))
        .context("Missing certificate field")?;
    let first = start + svg[start..].find('>').context("Missing field start")? + 1;
    let last = first + svg[first..].find("</text>").context("Missing field end")?;
    let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let plain: String = value.chars().filter(|c| !c.is_control()).collect();
    ensure!(
        !plain.trim().is_empty() && plain.len() <= 4096,
        "Check the certificate name or path"
    );
    svg.replace_range(
        first..last,
        &plain
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;"),
    );
    Ok(())
}

pub(super) fn title_and_code<'a>(label: &'a str, id: &str) -> (&'a str, String) {
    let code = match id.strip_prefix("org.hallpass.") {
        Some(slug) => format!("HP · {}", slug.to_ascii_uppercase()),
        None => id.to_owned(),
    };
    match label.rsplit_once('·') {
        Some((title, version))
            if version
                .trim()
                .strip_prefix('v')
                .is_some_and(|v| semver::Version::parse(v).is_ok()) =>
        {
            (title.trim(), format!("{code} · {}", version.trim()))
        }
        _ => (label, code),
    }
}

fn artwork(student: &str, label: &str, id: &str, date: NaiveDate) -> Result<usvg::Tree> {
    let mut svg = ART.to_owned();
    let (title, code) = title_and_code(label, id);
    let date = date.format("%-d %B %Y").to_string();
    set_text(&mut svg, "recipient", student)?;
    set_text(&mut svg, "subject", title)?;
    set_text(&mut svg, "path-code", &code)?;
    set_text(&mut svg, "completion-date", &date)?;

    let mut options = usvg::Options::default();
    let fonts = options.fontdb_mut();
    fonts.load_font_data(include_bytes!("../../../Vendor/Alegreya/Alegreya.ttf").to_vec());
    fonts.load_font_data(include_bytes!("../../../Vendor/Geist/Geist-Regular.ttf").to_vec());
    // Make OS fallback faces available for scripts outside the bundled alphabets.
    if student
        .chars()
        .chain(title.chars())
        .any(|ch| ch as u32 > 0x052f)
    {
        fonts.load_system_fonts();
    }

    // Fit actual shaped glyphs. A character count would treat “Li” and “Wm” alike.
    let tree = usvg::Tree::from_str(&svg, &options)?;
    let mut resized = false;
    for (field, max_width) in [("recipient", 920.), ("subject", 920.), ("path-code", 320.)] {
        let bounds = tree
            .node_by_id(field)
            .context("Missing certificate text")?
            .bounding_box();
        if bounds.width() > max_width {
            let scale = max_width / bounds.width();
            let x = bounds.x() + bounds.width() / 2.;
            let y = bounds.y() + bounds.height() / 2.;
            let tag = format!("<text id=\"{field}\"");
            let transform = format!(
                "{tag} transform=\"translate({} {}) scale({scale})\"",
                x * (1. - scale),
                y * (1. - scale)
            );
            svg = svg.replacen(&tag, &transform, 1);
            resized = true;
        }
    }
    if resized {
        return Ok(usvg::Tree::from_str(&svg, &options)?);
    }
    Ok(tree)
}

pub(super) fn make_pdf(student: &str, label: &str, id: &str, date: NaiveDate) -> Result<Vec<u8>> {
    let tree = artwork(student, label, id, date)?;
    // The engraving has four units per millimetre on landscape A4.
    svg2pdf::to_pdf(
        &tree,
        Default::default(),
        svg2pdf::PageOptions { dpi: 4. * 25.4 },
    )
    .map_err(|error| anyhow::anyhow!("Could not export certificate: {error}"))
}

pub(super) fn thumbnail(
    student: &str,
    label: &str,
    id: &str,
    date: NaiveDate,
) -> Result<tiny_skia::Pixmap> {
    // Carry the exact PDF glyph outlines into the app's renderer.
    let svg = artwork(student, label, id, date)?.to_string(&Default::default());
    let tree = resvg::usvg::Tree::from_str(&svg, &Default::default())?;
    let mut image = tiny_skia::Pixmap::new(tree.size().width() as u32, tree.size().height() as u32)
        .context("Could not allocate certificate preview")?;
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut image.as_mut());
    Ok(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_version_from_saved_title_only_for_versioned_paths() {
        assert_eq!(
            title_and_code("Computer Science   ·   v1.2.0", "org.hallpass.cs"),
            ("Computer Science", "HP · CS · v1.2.0".into())
        );
        assert_eq!(
            title_and_code("Music · voice", "edu.music"),
            ("Music · voice", "edu.music".into())
        );
    }

    #[test]
    fn names_and_path_details_stay_literal_and_inside_their_rules() -> Result<()> {
        let mut slot = r#"<text id="test">placeholder</text>"#.to_owned();
        set_text(&mut slot, "test", "A & B <Guest>")?;
        assert_eq!(slot, r#"<text id="test">A &amp; B &lt;Guest&gt;</text>"#);
        let title = "A very long course name covering the history of music, poetry and theatre";
        let code = "edu.sample.my-very-long-interdisciplinary-course-name";
        let student = "Ana María Fernández-Domínguez dos Santos & O’Neill";
        let day = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        let tree = artwork(student, title, code, day)?;
        for (id, center, width) in [
            ("recipient", 594., 920.),
            ("subject", 594., 920.),
            ("path-code", 887., 320.),
        ] {
            let b = tree.node_by_id(id).unwrap().abs_bounding_box();
            assert!(b.width() <= width + 0.1, "{id} too wide: {b:?}");
            assert!(
                (b.x() + b.width() / 2. - center).abs() < 3.,
                "{id} off-center: {b:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn print_and_preview_use_the_earned_record() -> Result<()> {
        let day = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        let student = "Renée Valdés";
        let title = "Computer Science   ·   v1.2.0";
        let code = "org.hallpass.cs";
        let pdf = make_pdf(student, title, code, day)?;
        assert!(pdf.starts_with(b"%PDF-"));
        let objects = String::from_utf8_lossy(&pdf);
        assert!(objects.contains("/ToUnicode") && objects.contains("/FontFile2"));
        let sample = thumbnail(student, title, code, day)?;
        assert_eq!((sample.width(), sample.height()), (1188, 840));
        if let Some(dir) = std::env::var_os("HALL_PASS_CERTIFICATE_SAMPLE_DIR") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::write(dir.join("sample.pdf"), pdf)?;
            sample.save_png(dir.join("sample.png"))?;
        }
        Ok(())
    }
}
