use super::*;
pub(in crate::syntax_materializer) fn tree_label(node: TreeNodeRef<'_>) -> String {
    for key in ["name", "id", "arg", "attr", "module", "path", "function"] {
        if let Some(label) = node.field_label(key) {
            if !label.is_empty() {
                return label;
            }
        }
    }
    if let Some(label) = node.field_label("value") {
        if !label.is_empty() {
            return label;
        }
    }
    let text = node.text().trim();
    if text.is_empty() {
        node.node_type().to_string()
    } else {
        text.to_string()
    }
}
