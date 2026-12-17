use super::*;
pub(super) fn syntax_label(node: Node<'_>, source_bytes: &[u8]) -> String {
    if let Some(name) = node.child_by_field_name("name") {
        return node_text(name, source_bytes)
            .map(|value| clean_label(&value))
            .unwrap_or_default();
    }
    if node.kind() == "attribute" {
        let object = node
            .child_by_field_name("object")
            .map(|child| syntax_label(child, source_bytes))
            .unwrap_or_default();
        let attribute = node
            .child_by_field_name("attribute")
            .and_then(|child| node_text(child, source_bytes))
            .map(|value| clean_label(&value))
            .unwrap_or_default();
        if !object.is_empty() && !attribute.is_empty() {
            return format!("{object}.{attribute}");
        }
        if !attribute.is_empty() {
            return attribute;
        }
    }
    node_text(node, source_bytes)
        .map(|value| clean_label(&value))
        .unwrap_or_default()
}
