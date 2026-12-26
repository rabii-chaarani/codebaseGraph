use super::*;
pub(in crate::syntax_materializer) fn parameter_child_ids(
    nodes: &NativeSyntaxArena<'_>,
    function_node: TreeNodeRef<'_>,
) -> Vec<usize> {
    function_node
        .children
        .iter()
        .filter_map(|child_id| nodes.get_node(*child_id))
        .filter(|child| child.node_type() == "parameters")
        .flat_map(|parameters| parameters.children.iter().copied())
        .filter(|child_id| {
            nodes.get_node(*child_id).is_some_and(|child| {
                matches!(
                    child.node_type(),
                    "identifier" | "typed_parameter" | "default_parameter" | "parameter"
                )
            })
        })
        .collect()
}
pub(in crate::syntax_materializer) fn parameter_capture(
    node: TreeNodeRef<'_>,
    language: &str,
) -> Capture {
    if language != "python" {
        let mut capture = tree_capture(node);
        capture.capture_name = "parameter".to_string();
        capture.label = parameter_label(node);
        return capture;
    }
    tree::from_node(
        node,
        String::new(),
        "arg".to_string(),
        parameter_label(node),
        vec!["arg".to_string()],
    )
}
