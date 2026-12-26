use super::*;
pub(super) fn render_citations(citations: &[Citation]) -> String {
    if citations.is_empty() {
        return String::new();
    }

    let items = citations
        .iter()
        .map(|citation| {
            let link = citation
                .href
                .as_deref()
                .map(|href| format!(" <a href=\"{}\">Source</a>", escape_html(href)))
                .unwrap_or_default();
            format!(
                "<li><strong>[{number}]</strong> {text}{link}</li>",
                number = citation.number,
                text = escape_html(&citation.text),
                link = link,
            )
        })
        .collect::<Vec<_>>()
        .join("");

    format!(
        "<section aria-labelledby=\"citations\"><h2 id=\"citations\">Citations</h2><ol class=\"citation-list\">{items}</ol></section>"
    )
}

pub(super) fn render_backlinks(
    bundle: &Bundle,
    bundle_index: &BundleIndex<'_>,
    concept: &Concept,
    routes: &RouteHelper,
) -> Result<String, RenderError> {
    if concept.backlinks.is_empty() {
        return Ok(String::new());
    }

    let mut items = String::new();
    for backlink in &concept.backlinks {
        let title = source_title(bundle_index, &backlink.source_id);
        let href = routes.concept(
            &bundle.id,
            &backlink.source_id,
            backlink.fragment.as_deref(),
        )?;
        items.push_str(&format!(
            "<li><a href=\"{href}\">{title}</a><p class=\"muted\">{context}</p></li>",
            href = escape_html(&href.route),
            title = escape_html(title),
            context = escape_html(backlink.context.as_deref().unwrap_or("Referenced concept")),
        ));
    }

    Ok(format!(
        "<section aria-labelledby=\"backlinks\"><h2 id=\"backlinks\">Backlinks</h2><ul class=\"link-list\">{items}</ul></section>"
    ))
}

pub(super) fn source_title<'a>(index: &BundleIndex<'a>, id: &'a str) -> &'a str {
    index
        .concepts
        .get(id)
        .map(|source| source.display_title())
        .unwrap_or(id)
}
