use super::*;
pub(super) fn sanitize_markdown(
    markdown: &str,
    link_targets: &HashMap<String, LinkTarget>,
    headings: &[Heading],
) -> Result<String, RenderError> {
    let parser = Parser::new_ext(markdown, markdown_options());
    let mut headings = headings.iter();
    let rewritten_events = parser.map(|mut event| {
        match &mut event {
            Event::Start(Tag::Heading { id, .. }) => {
                *id = headings.next().map(|h| CowStr::from(h.id.clone()))
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                if let Some(t) = link_targets.get(dest_url.as_ref()) {
                    *dest_url = CowStr::from(t.href.clone());
                }
            }
            Event::InlineHtml(html) => return Event::Html(html.clone()),
            _ => {}
        }
        event
    });
    let mut rendered = String::new();
    html::push_html(&mut rendered, rewritten_events);
    Ok(clean_html(&rendered))
}
fn markdown_options() -> Options {
    let mut options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES;
    options.insert(Options::ENABLE_GFM);
    options
}
