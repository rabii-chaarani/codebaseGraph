use super::*;
pub(super) fn extract_citations(body: &str) -> Vec<Citation> {
    let lines = body.lines().collect::<Vec<_>>();
    let mut citations = Vec::new();
    let mut citations_level = 0usize;
    let mut index = 0usize;
    while index < lines.len() {
        let line = lines[index];
        if let Some((level, heading)) = parse_heading_line(line.trim()) {
            if heading.eq_ignore_ascii_case("citations") {
                citations_level = level;
                index += 1;
                continue;
            }
            if citations_level != 0 && level <= citations_level {
                break;
            }
        }
        if citations_level != 0 {
            if let Some((number, text, consumed)) = parse_list_item(&lines, index) {
                citations.push(citation(number, text));
                index += consumed;
                continue;
            }
        }
        index += 1;
    }
    citations
}
pub(super) fn citation(number: u32, text: String) -> Citation {
    Citation {
        number,
        href: extract_first_href(&text),
        text,
    }
}
