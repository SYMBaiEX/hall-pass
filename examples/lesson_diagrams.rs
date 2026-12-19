//! Run after website/generate.py. Only the protected lesson receives the matching outlines.
use resvg::usvg;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs};
fn outline(source: &str, modern: bool) -> anyhow::Result<String> {
    let svg = hall_pass::diagram::render(source, modern)
        .ok_or_else(|| anyhow::anyhow!("Unsupported diagram"))?;
    let mut opts = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..Default::default()
    };
    opts.fontdb_mut().load_font_data(if modern {
        include_bytes!("../Vendor/Geist/Geist-Regular.ttf").to_vec()
    } else {
        include_bytes!("../Vendor/Alegreya/Alegreya.ttf").to_vec()
    });
    let tree = usvg::Tree::from_str(&svg, &opts)?;
    Ok(tree.to_string(&usvg::WriteOptions::default()))
}
fn main() -> anyhow::Result<()> {
    let mut cache = BTreeMap::new();
    for file in fs::read_dir("website/.study/data/lessons")? {
        let lesson: serde_json::Value = serde_json::from_slice(&fs::read(file?.path())?)?;
        let body = lesson["body"].as_str().unwrap_or_default();
        for block in body.split("```mermaid\n").skip(1) {
            let Some((src, _)) = block.split_once("```") else {
                continue;
            };
            let src = src.trim();
            let key = format!("{:x}", Sha256::digest(src));
            cache.insert(key, [outline(src, false)?, outline(src, true)?]);
        }
    }
    println!("{} lesson diagrams", cache.len());
    fs::write(
        "website/lesson-diagrams.json",
        serde_json::to_string_pretty(&cache)? + "\n",
    )?;
    Ok(())
}
