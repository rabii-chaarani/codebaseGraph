use super::*;
pub(super) fn import_module(node: Node<'_>, source_bytes: &[u8]) -> String {
    match node.kind() {
        "preproc_include" => node
            .child_by_field_name("path")
            .and_then(|path| node_text(path, source_bytes))
            .map(|value| strip_import_delimiters(&value))
            .unwrap_or_default(),
        "use_declaration" => named_children(node)
            .into_iter()
            .next()
            .and_then(|child| node_text(child, source_bytes))
            .map(|value| clean_label(&value))
            .unwrap_or_default(),
        "import_declaration" => declaration(node, source_bytes),
        "use_statement" => first_descendant_text(node, source_bytes, &["module_name", "name"]),
        _ => String::new(),
    }
}

fn declaration(node: Node<'_>, source_bytes: &[u8]) -> String {
    for candidate_type in [
        "interpreted_string_literal_content",
        "raw_string_literal_content",
        "interpreted_string_literal",
        "raw_string_literal",
        "string_literal",
    ] {
        let label = first_descendant_text(node, source_bytes, &[candidate_type]);
        if !label.is_empty() {
            return strip_import_delimiters(&label);
        }
    }
    String::new()
}
