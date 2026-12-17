use super::*;
pub(super) fn parameter_annotation_from_text(
    node: Node<'_>,
    source_bytes: &[u8],
) -> Option<String> {
    let text = node_text(node, source_bytes)?;
    let annotation = text
        .split_once(':')?
        .1
        .split_once('=')
        .map(|(left, _)| left)
        .unwrap_or_else(|| text.split_once(':').map(|(_, right)| right).unwrap_or(""))
        .trim();
    if annotation.is_empty() {
        None
    } else {
        Some(annotation.to_string())
    }
}
