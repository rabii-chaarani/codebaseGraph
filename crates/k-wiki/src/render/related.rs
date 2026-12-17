use super::*;
pub(super) fn render_related_context_panel(title: &str, items: &[RelatedContextItem]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let body = items
        .iter()
        .map(|item| {
            let link = item
                .href
                .as_deref()
                .map(|href| format!(" <a href=\"{}\">Open</a>", escape_html(href)))
                .unwrap_or_default();
            format!(
                "<li><strong>{kind}</strong> {title}<p>{summary}</p>{link}</li>",
                kind = escape_html(&item.kind),
                title = escape_html(&item.title),
                summary = escape_html(&item.summary),
                link = link,
            )
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        "<section class=\"panel\"><h2>{title}</h2><ul class=\"context-list\">{body}</ul></section>",
        title = escape_html(title),
        body = body,
    )
}

pub(super) fn render_related_context_inline(items: &[RelatedContextItem]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let body = items
        .iter()
        .map(|item| {
            item.href
                .as_deref()
                .map(|href| {
                    format!(
                        "<li><a href=\"{}\">{}</a></li>",
                        escape_html(href),
                        escape_html(&item.title)
                    )
                })
                .unwrap_or_else(|| format!("<li>{}</li>", escape_html(&item.title)))
        })
        .collect::<Vec<_>>()
        .join("");
    format!("<ul class=\"inline-list\">{body}</ul>")
}
