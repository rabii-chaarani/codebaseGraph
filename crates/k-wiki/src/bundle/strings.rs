use super::*;
pub(super) fn parse_optional_string(
    source_path: &str,
    line: Option<usize>,
    key: &str,
    value: &YamlValue,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    let reason = match value.as_str().map(str::trim) {
        Some("") if key == "type" => "must not be empty",
        Some("") => return None,
        Some(s) => return Some(s.to_owned()),
        None => "must be a string",
    };
    diagnostics.push(Diagnostic::error(
        "invalid_frontmatter",
        source_path,
        line,
        format!("field '{key}' {reason}"),
    ));
    None
}
