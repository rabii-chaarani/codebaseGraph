use super::*;
pub(super) fn direct_named_child_text(
    node: Node<'_>,
    source_bytes: &[u8],
    node_types: &[&str],
) -> String {
    named_children(node)
        .into_iter()
        .find(|child| {
            node_types
                .iter()
                .any(|node_type| child.kind() == *node_type)
        })
        .and_then(|child| node_text(child, source_bytes))
        .map(|value| clean_label(&value))
        .unwrap_or_default()
}
