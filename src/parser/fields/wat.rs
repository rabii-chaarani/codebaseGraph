use super::*;
pub(super) fn wat_import_parts(node: Node<'_>, source_bytes: &[u8]) -> (String, String) {
    let strings = named_children(node)
        .into_iter()
        .filter(|child| child.kind() == "string")
        .filter_map(|child| node_text(child, source_bytes))
        .map(|value| strip_import_delimiters(&value))
        .collect::<Vec<_>>();
    (
        strings.first().cloned().unwrap_or_default(),
        strings.get(1).cloned().unwrap_or_default(),
    )
}
