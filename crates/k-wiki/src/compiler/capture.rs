use super::*;
impl Capture {
    pub(super) fn end_heading(&mut self) {
        if let Some((level, text)) = self.heading.take() {
            let text = text.trim().to_string();
            if !text.is_empty() {
                let slug = unique_slug(&text, &mut self.counts);
                self.parsed.fragments.insert(slug.clone());
                self.parsed.headings.push(Heading {
                    level,
                    id: slug,
                    text,
                });
            }
        }
    }
    pub(super) fn end_link(&mut self) {
        if let Some(link) = self.link.take() {
            let raw_href = link.raw_href;
            let fragment = split_fragment(&raw_href)
                .1
                .filter(|fragment| !fragment.is_empty())
                .map(slugify_fragment);
            self.parsed.links.push(ParsedLink {
                raw_href,
                fragment,
                context: normalize_context(&link.context),
                line: link.line,
            });
        }
    }
    pub(super) fn text(&mut self, s: &str) {
        if let Some((_, h)) = &mut self.heading {
            h.push_str(s);
        }
        if let Some(l) = &mut self.link {
            l.context.push_str(s);
        }
    }
}
