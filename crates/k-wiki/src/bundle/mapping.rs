use super::*;
pub(super) fn parse_frontmatter_mapping(
    source_path: &str,
    mapping: yaml_serde::Mapping,
    key_lines: BTreeMap<String, usize>,
    diagnostics: &mut Vec<Diagnostic>,
) -> DocumentFrontmatter {
    let mut fields = StandardFrontmatter::default();
    let mut extensions = BTreeMap::new();
    for (raw_key, value) in mapping {
        let Some(key) = raw_key.as_str() else {
            diagnostics.push(invalid_key(source_path));
            continue;
        };
        let line = key_lines.get(key).copied();
        if let Some(slot) = string_slot(&mut fields, key) {
            *slot = parse_optional_string(source_path, line, key, &value, diagnostics);
        } else if key == "tags" {
            fields.tags = parse_tags(source_path, line, &value, diagnostics);
        } else if let Some(json) = yaml_value_to_json(source_path, line, &value, diagnostics) {
            extensions.insert(key.to_owned(), json);
        }
    }
    DocumentFrontmatter {
        fields,
        extensions,
        key_lines,
    }
}
fn invalid_key(source_path: &str) -> Diagnostic {
    Diagnostic::error(
        "invalid_frontmatter",
        source_path,
        Some(1),
        "frontmatter keys must be strings",
    )
}
