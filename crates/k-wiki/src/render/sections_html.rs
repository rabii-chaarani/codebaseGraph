use super::*;
pub(super) fn render_table_of_contents(headings: &[Heading]) -> String {
    if headings.is_empty() {
        return String::new();
    }
    let items = headings
        .iter()
        .filter(|heading| heading.level > 1)
        .map(|heading| {
            format!(
                "<li class=\"toc-level-{level}\"><a href=\"#{id}\">{text}</a></li>",
                level = heading.level,
                id = escape_html(&heading.id),
                text = escape_html(&heading.text),
            )
        })
        .collect::<Vec<_>>()
        .join("");
    if items.is_empty() {
        return String::new();
    }
    format!(
        "<nav class=\"panel\" aria-labelledby=\"toc-heading\"><h2 id=\"toc-heading\">Table of contents</h2><ol class=\"toc-list\">{items}</ol></nav>"
    )
}

pub(super) fn render_metadata_section(title: &str, rows: &[(String, String)]) -> String {
    let body = rows
        .iter()
        .map(|(term, value)| {
            format!(
                "<div><dt>{}</dt><dd>{}</dd></div>",
                escape_html(term),
                value
            )
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        "<section aria-labelledby=\"metadata-heading\"><h2 id=\"metadata-heading\">{title}</h2><dl class=\"metadata\">{body}</dl></section>",
        title = escape_html(title),
        body = body,
    )
}
