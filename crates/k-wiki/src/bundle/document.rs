use super::*;
pub(super) fn parse_markdown_entry(
    source_path: &str,
    content: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> BundleEntry {
    let split = split_frontmatter(content);
    let mut document = BundleDocument {
        has_frontmatter: split.frontmatter.is_some(),
        frontmatter_state: FrontmatterState::Absent,
        body_markdown: split.body.to_owned(),
        body_start_line: split.body_start_line,
    };

    if split.missing_closing_delimiter {
        diagnostics.push(missing_delimiter(source_path));
        document.frontmatter_state = FrontmatterState::Invalid;
    } else if let Some(frontmatter_source) = split.frontmatter {
        document.frontmatter_state = parse_state(
            source_path,
            frontmatter_source,
            split.frontmatter_start_line,
            diagnostics,
        );
    }
    BundleEntry {
        source_path: source_path.to_owned(),
        kind: classify_entry(source_path),
        document,
    }
}
fn missing_delimiter(source_path: &str) -> Diagnostic {
    Diagnostic::error(
        "invalid_frontmatter",
        source_path,
        Some(1),
        "frontmatter is missing a closing delimiter",
    )
}
