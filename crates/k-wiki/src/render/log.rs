use super::*;
pub(super) fn render_directory_log_entries(
    entries: &[LogEntry],
    routes: &RouteHelper,
    bundle: &Bundle,
) -> Result<String, RenderError> {
    let mut rows = String::new();
    for entry in entries {
        let href = if entry.scope_path.is_empty() {
            routes.bundle(&bundle.id)?.route
        } else {
            routes.directory(&bundle.id, &entry.scope_path)?.route
        };
        rows.push_str(&format!(
            "<li><article><h3><a href=\"{href}\">{category}</a></h3><p class=\"muted\">{date}</p><p>{text}</p></article></li>",
            href = escape_html(&href),
            category = escape_html(&entry.category),
            date = escape_html(&entry.date),
            text = escape_html(&entry.text),
        ));
    }

    Ok(format!(
        "<section aria-labelledby=\"directory-log\"><h2 id=\"directory-log\">Log entries</h2><ol class=\"timeline\">{rows}</ol></section>"
    ))
}
