use super::*;
pub(in crate::syntax_materializer) fn return_type_capture(
    nodes: &NativeSyntaxArena<'_>,
    function_node: TreeNodeRef<'_>,
    language: &str,
) -> Option<Capture> {
    if language == "python" {
        return first_child_with_type(nodes, function_node, &["type", "type_identifier"])
            .map(tree_capture);
    }
    json_field_label(function_node, "return_type")
        .or_else(|| json_field_label(function_node, "returns"))
        .map(|label| Capture {
            capture_name: "return_type".to_string(),
            node_type: "return_type".to_string(),
            label,
            text: function_node.text().to_string(),
            line_start: function_node.line_start(),
            line_end: function_node.line_end(),
            byte_start: function_node.byte_start(),
            byte_end: function_node.byte_end(),
            fields: Vec::new(),
        })
}

pub(in crate::syntax_materializer) fn first_child_with_type<'a>(
    nodes: &'a NativeSyntaxArena<'_>,
    node: TreeNodeRef<'_>,
    node_types: &[&str],
) -> Option<TreeNodeRef<'a>> {
    node.children.iter().find_map(|child_id| {
        let child = nodes.get_node(*child_id)?;
        if node_types
            .iter()
            .any(|node_type| child.node_type() == *node_type)
        {
            Some(child)
        } else {
            None
        }
    })
}
