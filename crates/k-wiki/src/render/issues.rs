use super::*;
pub(super) fn render_concept_diagnostics(
    bundle: &Bundle,
    bundle_index: &BundleIndex<'_>,
    concept: &Concept,
    routes: &RouteHelper,
) -> Result<String, RenderError> {
    let diagnostics = bundle_index
        .diagnostics()
        .into_iter()
        .filter(|diagnostic| diagnostic.source_path == concept.source_path)
        .collect::<Vec<_>>();
    if diagnostics.is_empty() {
        return Ok(String::new());
    }

    let diagnostics_route = routes.diagnostics(&bundle.id, None)?.route;
    let items = diagnostic_items(&diagnostics, &diagnostics_route);
    Ok(format!(
        "<section aria-labelledby=\"concept-diagnostics\"><h2 id=\"concept-diagnostics\">Diagnostics</h2><ul class=\"link-list\">{items}</ul></section>"
    ))
}

pub(super) fn diagnostic_items(
    diagnostics: &[RenderedDiagnostic],
    diagnostics_route: &str,
) -> String {
    diagnostics
        .iter()
        .map(|diagnostic| {
            format!(
                "<li><a href=\"{route}#{anchor}\">{code}</a>: {message}</li>",
                route = escape_html(diagnostics_route),
                anchor = escape_html(&diagnostic.anchor),
                code = escape_html(&diagnostic.code),
                message = escape_html(&diagnostic.message),
            )
        })
        .collect::<Vec<_>>()
        .join("")
}
