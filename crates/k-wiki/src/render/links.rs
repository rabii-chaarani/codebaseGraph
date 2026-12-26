use super::*;

fn link_items(items: &[LinkItem]) -> String {
    items
        .iter()
        .map(|item| {
            format!(
                "<li><a href=\"{href}\">{label}</a></li>",
                href = escape_html(&item.href),
                label = escape_html(&item.label),
            )
        })
        .collect()
}

pub(super) fn render_link_list_panel(title: &str, items: &[LinkItem]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let body = link_items(items);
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
    let body = link_items(items);
    format!(
        "<nav aria-label=\"{title}\"><ul class=\"page-nav\">{body}</ul></nav>",
        title = escape_attribute(title),
        body = body,
    )
}

#[cfg(test)]
#[test]
fn shared_list_items_escape_labels_and_destinations() {
    let items = [LinkItem {
        href: "a?x=1&y=\"2\"".into(),
        label: "<go>".into(),
    }];
    assert_eq!(
        link_items(&items),
        "<li><a href=\"a?x=1&amp;y=&quot;2&quot;\">&lt;go&gt;</a></li>"
    );
    assert!(render_link_list_panel("unused", &[]).is_empty());
    assert!(render_link_list_nav("unused", &[]).is_empty());
}
