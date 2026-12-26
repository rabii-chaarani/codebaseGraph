use super::*;
pub(in crate::syntax_materializer) fn parameter_label(node: TreeNodeRef<'_>) -> String {
    let label = tree_label(node);
    label
        .split_once(':')
        .map(|(left, _)| left)
        .unwrap_or(label.as_str())
        .split_once('=')
        .map(|(left, _)| left)
        .unwrap_or_else(|| {
            label
                .split_once(':')
                .map(|(left, _)| left)
                .unwrap_or(label.as_str())
        })
        .trim()
        .trim_start_matches('*')
        .to_string()
}
