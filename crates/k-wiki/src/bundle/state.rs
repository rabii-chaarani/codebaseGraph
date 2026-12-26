use super::*;
pub(super) fn parse_state(
    source_path: &str,
    frontmatter_source: &str,
    start: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> FrontmatterState {
    let key_lines = frontmatter_key_lines(frontmatter_source, start);
    match yaml_serde::from_str::<YamlValue>(frontmatter_source) {
        Ok(YamlValue::Mapping(mapping)) => {
            let frontmatter =
                parse_frontmatter_mapping(source_path, mapping, key_lines, diagnostics);
            FrontmatterState::Parsed(Box::new(frontmatter))
        }
        Ok(_) => {
            diagnostics.push(Diagnostic::error(
                "invalid_frontmatter",
                source_path,
                Some(start),
                "frontmatter must be a YAML mapping",
            ));
            FrontmatterState::Invalid
        }

        Err(error) => {
            diagnostics.push(invalid_yaml(source_path, frontmatter_source, start, error));
            FrontmatterState::Invalid
        }
    }
}
pub(super) fn invalid_yaml(
    source_path: &str,
    frontmatter_source: &str,
    start: usize,
    error: yaml_serde::Error,
) -> Diagnostic {
    Diagnostic::error(
        "invalid_frontmatter",
        source_path,
        error.location().map(|location| {
            let relative_line = location
                .line()
                .min(frontmatter_source.lines().count().max(1));
            start + relative_line - 1
        }),
        yaml_error_message(&error, "frontmatter contains invalid YAML", start),
    )
}
