//! Native layout shared by Mac and the protected browser lesson compiler.
pub fn render(source: &str, modern: bool) -> Option<String> {
    if source.len() > 2048 || source.lines().count() > 32 {
        return None;
    }
    Some({
        if !matches!(
            source.split_whitespace().next()?,
            "graph" | "flowchart" | "sequenceDiagram"
        ) || ["%%", "click ", "href", "<img", ";", "&"]
            .iter()
            .any(|s| source.contains(s))
            || source.matches('>').count() > 40
        {
            return None;
        }
        let mut options = mermaid_rs_renderer::RenderOptions::modern();
        options.theme.font_size = 19.;
        options.theme.font_family = if modern { "Geist" } else { "Alegreya" }.into();
        std::panic::catch_unwind(|| mermaid_rs_renderer::render_with_options(source, options))
            .ok()?
            .ok()?
    })
}
