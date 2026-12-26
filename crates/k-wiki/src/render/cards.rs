use super::*;
pub(super) fn render_breadcrumbs(items: &[Breadcrumb]) -> String {
    let body = items
        .iter()
        .map(|item| match &item.href {
            Some(href) => format!(
                "<li><a href=\"{href}\">{label}</a></li>",
                href = escape_html(href),
                label = escape_html(&item.label),
            ),
            None => format!(
                "<li><span aria-current=\"page\">{label}</span></li>",
                label = escape_html(&item.label),
            ),
        })
        .collect::<Vec<_>>()
        .join("");
    format!("<nav class=\"breadcrumbs\" aria-label=\"Breadcrumbs\"><ol>{body}</ol></nav>")
}

pub(super) fn render_concept_cards(
    bundle: &Bundle,
    concepts: &[&Concept],
    routes: &RouteHelper,
) -> Result<String, RenderError> {
    if concepts.is_empty() {
        return Ok(
            "<section class=\"panel\"><h2>Concepts</h2><p>No concepts published.</p></section>"
                .to_owned(),
        );
    }

    let mut cards = String::new();
    for concept in concepts {
        let href = routes.concept(&bundle.id, &concept.id, None)?;
        cards.push_str(&format!(
            "<article class=\"panel\"><h2><a href=\"{href}\">{title}</a></h2><p class=\"muted\">{concept_type}</p><p>{description}</p></article>",
            href = escape_html(&href.route),
            title = escape_html(concept.display_title()),
            concept_type = escape_html(&concept.concept_type),
            description = escape_html(concept.description.as_deref().unwrap_or("No description.")),
        ));
    }

    Ok(format!(
        "<section aria-labelledby=\"concept-listing\"><h2 id=\"concept-listing\">Concepts</h2><div class=\"panel-grid\">{cards}</div></section>"
    ))
}
