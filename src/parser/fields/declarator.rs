use super::*;
pub(super) fn declarator_name(node: Option<Node<'_>>, source_bytes: &[u8]) -> String {
    let Some(node) = node else {
        return String::new();
    };

    preferred(node, source_bytes).unwrap_or_else(|| fallback(node, source_bytes))
}
fn preferred(node: Node<'_>, source_bytes: &[u8]) -> Option<String> {
    for field_name in ["name", "declarator"] {
        let Some(child) = node.child_by_field_name(field_name) else {
            continue;
        };
        let label = if field_name == "declarator" {
            declarator_name(Some(child), source_bytes)
        } else {
            node_text(child, source_bytes)
                .map(|value| clean_label(&value))
                .unwrap_or_default()
        };
        if !label.is_empty() {
            return Some(label);
        }
    }

    None
}
fn fallback(node: Node<'_>, source_bytes: &[u8]) -> String {
    if matches!(
        node.kind(),
        "identifier"
            | "field_identifier"
            | "type_identifier"
            | "qualified_identifier"
            | "namespace_identifier"
    ) {
        return node_text(node, source_bytes)
            .map(|value| clean_label(&value))
            .unwrap_or_default();
    }
    for child in named_children(node) {
        let label = declarator_name(Some(child), source_bytes);
        if !label.is_empty() {
            return label;
        }
    }
    String::new()
}
