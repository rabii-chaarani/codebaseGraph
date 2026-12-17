use super::*;
pub(super) fn node_types(node: Node<'_>) -> BTreeSet<String> {
    let mut types = BTreeSet::new();
    collect_node_types(node, &mut types);
    types
}

fn collect_node_types(node: Node<'_>, types: &mut BTreeSet<String>) {
    let kind = node.kind();
    if !kind.is_empty() {
        types.insert(kind.to_string());
    }
    for child in named_children(node) {
        collect_node_types(child, types);
    }
}
