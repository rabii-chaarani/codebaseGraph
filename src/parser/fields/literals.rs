use super::*;
pub(super) fn apply(node: Node<'_>, source_bytes: &[u8], fields: &mut BTreeMap<String, Value>) {
    let node_type = node.kind();
    if matches!(
        node_type,
        "string" | "integer" | "float" | "true" | "false" | "none"
    ) {
        let label = node_text(node, source_bytes)
            .map(|value| strip_literal_delimiters(&value))
            .unwrap_or_default();
        if !label.is_empty() {
            fields.insert("value".to_string(), json!(label));
        }
    }
    if matches!(node_type, "typed_parameter" | "default_parameter") {
        if let Some(type_node) = node.child_by_field_name("type") {
            let label = syntax_label(type_node, source_bytes);
            if !label.is_empty() {
                fields.insert("annotation".to_string(), json!(label));
            }
        } else if let Some(label) = parameter_annotation_from_text(node, source_bytes) {
            fields.insert("annotation".to_string(), json!(label));
        }
    }
}
