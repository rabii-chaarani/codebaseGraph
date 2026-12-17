use super::*;
pub(super) fn render_link_list_panel(title: &str, items: &[LinkItem]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let body = items
        .iter()
        .map(|item| {
            format!(
                "<li><a href=\"{href}\">{label}</a></li>",
                href = escape_html(&item.href),
                label = escape_html(&item.label),
            )
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        "<section class=\"panel\"><h2>{title}</h2><ul class=\"link-list\">{body}</ul></section>",
        title = escape_html(title),
        body = body,
    )
}

pub(super) fn render_link_list_nav(title: &str, items: &[LinkItem]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let body = items
        .iter()
        .map(|item| {
            format!(
                "<li><a href=\"{href}\">{label}</a></li>",
                href = escape_html(&item.href),
                label = escape_html(&item.label),
            )
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        "<nav aria-label=\"{title}\"><ul class=\"page-nav\">{body}</ul></nav>",
        title = escape_attribute(title),
        body = body,
    )
}
