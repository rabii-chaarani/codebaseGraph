use super::*;
pub(super) fn parse_markdown(body: &str) -> ParsedMarkdown {
    let mut state = Capture::default();
    for (event, range) in Parser::new(body).into_offset_iter() {
        state.consume(event, body, range.start);
    }
    state.parsed.citations = extract_citations(body);
    state.parsed
}
impl Capture {
    pub(super) fn consume(&mut self, event: Event<'_>, body: &str, offset: usize) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                self.heading = Some((heading_level(level), String::new()))
            }
            Event::End(TagEnd::Heading(_)) => self.end_heading(),
            Event::Start(Tag::Link { dest_url, .. }) => {
                self.link = Some(LinkCapture {
                    raw_href: dest_url.to_string(),
                    context: String::new(),
                    line: Some(line_number(body, offset)),
                })
            }
            Event::End(TagEnd::Link) => self.end_link(),
            Event::Text(s) | Event::Code(s) => self.text(&s),
            Event::SoftBreak | Event::HardBreak => self.text(" "),
            _ => {}
        }
    }
}
