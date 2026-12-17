use super::*;
pub(super) fn named_children(node: Node<'_>) -> Vec<Node<'_>> {
    (0..node.named_child_count())
        .filter_map(|index| node.named_child(index))
        .collect()
}

pub(in crate::parser) fn named_children_with_indices(node: Node<'_>) -> Vec<(usize, Node<'_>)> {
    (0..node.child_count())
        .filter_map(|index| {
            let child = node.child(index)?;
            child.is_named().then_some((index, child))
        })
        .collect()
}

pub(super) fn first_descendant<'a>(node: Node<'a>, node_types: &[&str]) -> Option<Node<'a>> {
    for child in named_children(node) {
        if node_types
            .iter()
            .any(|node_type| child.kind() == *node_type)
        {
            return Some(child);
        }
        if let Some(found) = first_descendant(child, node_types) {
            return Some(found);
        }
    }
    None
}

pub(super) fn first_descendant_text(
    node: Node<'_>,
    source_bytes: &[u8],
    node_types: &[&str],
) -> String {
    first_descendant(node, node_types)
        .and_then(|descendant| node_text(descendant, source_bytes))
        .map(|value| clean_label(&value))
        .unwrap_or_default()
}
