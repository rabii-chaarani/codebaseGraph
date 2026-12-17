use super::*;
pub(super) fn build_snippet(
    document: &SearchDocument,
    normalized_query: &str,
    tokens: &[String],
) -> Option<String> {
    let fields = snippet_candidates(document);

    fields.into_iter().find_map(|value| {
        highlight::highlight_match(&value, normalized_query, tokens)
            .map(|snippet| truncate_snippet(&snippet))
    })
}

fn snippet_candidates(document: &SearchDocument) -> Vec<String> {
    let mut fields = vec![document.title.clone()];
    fields.extend(document.description.iter().cloned());
    fields.extend(document.headings.iter().map(|heading| heading.text.clone()));
    fields.extend(document.scalar_extensions.iter().cloned());
    fields.extend(document.citations.iter().map(citation_text));
    fields.push(document.body_markdown.clone());
    fields
}

fn truncate_snippet(snippet: &str) -> String {
    snippet.chars().take(MAX_SNIPPET_LEN).collect()
}
pub(super) fn escape_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped
}
