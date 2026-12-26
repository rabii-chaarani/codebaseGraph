use super::*;
pub(in crate::syntax_materializer) fn tree_capture(node: TreeNodeRef<'_>) -> Capture {
    from_node(
        node,
        node.capture_name().to_string(),
        node.node_type().to_string(),
        tree_label(node),
        node.field_keys(),
    )
}
pub(super) fn from_node(
    node: TreeNodeRef<'_>,
    capture_name: String,
    node_type: String,
    label: String,
    fields: Vec<String>,
) -> Capture {
    Capture {
        capture_name,
        node_type,
        label,
        text: node.text().to_string(),
        line_start: node.line_start(),
        line_end: node.line_end(),
        byte_start: node.byte_start(),
        byte_end: node.byte_end(),
        fields,
    }
}

pub(in crate::syntax_materializer) fn should_derive_root_module(
    language: &str,
    root_node_type: &str,
) -> bool {
    !(matches!(root_node_type, "source_file")
        || (language == "python" && root_node_type == "module")
        || (language == "markdown" && root_node_type == "Module"))
}

pub(in crate::syntax_materializer) fn json_field_label(
    node: TreeNodeRef<'_>,
    field: &str,
) -> Option<String> {
    node.field_label(field)
}
