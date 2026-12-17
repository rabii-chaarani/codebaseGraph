use super::*;

pub(super) fn clean_html(rendered: &str) -> String {
    let tags = allowed_tags();
    let clean_content_tags = HashSet::from(["math", "script", "style", "svg", "template"]);
    let mut tag_attributes = HashMap::new();
    tag_attributes.insert("a", HashSet::from(["href", "title"]));
    tag_attributes.insert("th", HashSet::from(["colspan", "rowspan", "scope"]));
    tag_attributes.insert("td", HashSet::from(["colspan", "rowspan"]));
    tag_attributes.insert("h1", HashSet::from(["id"]));
    tag_attributes.insert("h2", HashSet::from(["id"]));
    tag_attributes.insert("h3", HashSet::from(["id"]));
    tag_attributes.insert("h4", HashSet::from(["id"]));
    tag_attributes.insert("h5", HashSet::from(["id"]));
    tag_attributes.insert("h6", HashSet::from(["id"]));
    let schemes = HashSet::from(["http", "https", "mailto"]);

    HtmlSanitizer::default()
        .tags(tags)
        .clean_content_tags(clean_content_tags)
        .tag_attributes(tag_attributes)
        .url_schemes(schemes)
        .url_relative(UrlRelative::PassThrough)
        .link_rel(Some("nofollow noopener noreferrer"))
        .clean(rendered)
        .to_string()
}
fn allowed_tags() -> HashSet<&'static str> {
    HashSet::from([
        "a",
        "blockquote",
        "br",
        "code",
        "del",
        "em",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "hr",
        "li",
        "ol",
        "p",
        "pre",
        "strong",
        "table",
        "tbody",
        "td",
        "th",
        "thead",
        "tr",
        "ul",
    ])
}
