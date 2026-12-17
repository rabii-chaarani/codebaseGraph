use super::*;
pub(in crate::syntax_materializer) fn assignment_target_label(
    nodes: &NativeSyntaxArena<'_>,
    node: TreeNodeRef<'_>,
) -> Option<String> {
    json_field_label(node, "target").or_else(|| {
        node.children
            .iter()
            .filter_map(|child_id| nodes.get_node(*child_id))
            .find(|child| !matches!(child.node_type(), "call" | "call_expression"))
            .map(tree_label)
            .filter(|label| !label.is_empty())
    })
}

pub(in crate::syntax_materializer) fn call_value_child(
    nodes: &NativeSyntaxArena<'_>,
    node: TreeNodeRef<'_>,
) -> Option<usize> {
    node.children.iter().copied().find(|child_id| {
        nodes
            .get_node(*child_id)
            .is_some_and(|child| matches!(child.node_type(), "call" | "call_expression"))
    })
}
