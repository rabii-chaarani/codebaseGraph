use super::*;
fn parameter_annotation_label(
    nodes: &NativeSyntaxArena<'_>,
    node: TreeNodeRef<'_>,
) -> Option<String> {
    json_field_label(node, "annotation").or_else(|| {
        node.children
            .iter()
            .filter_map(|child_id| nodes.get_node(*child_id))
            .find(|child| {
                matches!(
                    child.node_type(),
                    "type" | "type_identifier" | "qualified_type" | "annotation"
                )
            })
            .map(tree_label)
            .filter(|label| !label.is_empty())
    })
}

pub(in crate::syntax_materializer) fn parameter_annotation_capture(
    nodes: &NativeSyntaxArena<'_>,
    node: TreeNodeRef<'_>,
    language: &str,
) -> Option<Capture> {
    if language == "python" {
        if let Some(type_child) = first_child_with_type(nodes, node, &["type", "type_identifier"]) {
            return Some(tree_capture(type_child));
        }
        return json_field_label(node, "annotation").map(|label| typed(node, label, true));
    }
    parameter_annotation_label(nodes, node).map(|label| typed(node, label, false))
}
pub(in crate::syntax_materializer) fn typed(
    node: TreeNodeRef<'_>,
    label: String,
    python: bool,
) -> Capture {
    Capture {
        capture_name: String::new(),
        node_type: if python { "type" } else { "type_annotation" }.to_string(),
        label,
        text: node.text().to_string(),
        line_start: node.line_start(),
        line_end: node.line_end(),
        byte_start: node.byte_start(),
        byte_end: node.byte_end(),
        fields: if python {
            vec!["id".to_string()]
        } else {
            Vec::new()
        },
    }
}
