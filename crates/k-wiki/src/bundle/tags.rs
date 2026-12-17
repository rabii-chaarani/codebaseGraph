use super::*;
pub(super) fn parse_tags(
    source_path: &str,
    line: Option<usize>,
    value: &YamlValue,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<String> {
    if let Some(text) = value.as_str() {
        return vec![text.trim().to_owned()];
    }

    let Some(sequence) = value.as_sequence() else {
        diagnostics.push(Diagnostic::error(
            "invalid_frontmatter",
            source_path,
            line,
            "field 'tags' must be a string or sequence of strings",
        ));
        return Vec::new();
    };

    tag_list(sequence, source_path, line, diagnostics)
}
pub(super) fn tag_list(
    sequence: &[YamlValue],
    source_path: &str,
    line: Option<usize>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<String> {
    let mut tags = Vec::new();
    for item in sequence {
        match item.as_str().map(str::trim) {
            Some(tag) if !tag.is_empty() => tags.push(tag.to_owned()),
            _ => diagnostics.push(Diagnostic::error(
                "invalid_frontmatter",
                source_path,
                line,
                "field 'tags' must contain only non-empty strings",
            )),
        }
    }
    tags
}
