use super::*;
pub(in crate::syntax_materializer) fn semantic_child_ids(
    nodes: &NativeSyntaxArena<'_>,
    parent: TreeNodeRef<'_>,
    language: &str,
) -> Vec<usize> {
    let mut child_ids = Vec::new();
    for child_id in parent.children {
        let Some(child) = nodes.get_node(*child_id) else {
            continue;
        };
        if should_inline_child(child, language) {
            child_ids.extend(semantic_child_ids(nodes, child, language));
        } else if should_traverse_child(parent, child, language) {
            child_ids.push(*child_id);
        }
    }
    child_ids
}

fn should_inline_child(child: TreeNodeRef<'_>, language: &str) -> bool {
    (language == "python" && child.node_type() == "block")
        || (language == "fortran" && child.node_type() == "variable_declaration")
}
