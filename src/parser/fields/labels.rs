use super::*;
pub(super) fn apply(node: Node<'_>, source_bytes: &[u8], fields: &mut BTreeMap<String, Value>) {
    let node_type = node.kind();

    match node_type {
        "call" => label(node, source_bytes, fields, "function", "func"),
        "assignment" => {
            label(node, source_bytes, fields, "left", "target");
            label(node, source_bytes, fields, "right", "value");
        }
        "attribute" => {
            label(node, source_bytes, fields, "object", "value");
            label(node, source_bytes, fields, "attribute", "attr");
        }
        _ => {}
    }
}
fn label(
    node: Node<'_>,
    source_bytes: &[u8],
    fields: &mut BTreeMap<String, Value>,
    name: &str,
    key: &str,
) {
    if let Some(child) = node.child_by_field_name(name) {
        let text = syntax_label(child, source_bytes);
        if !text.is_empty() {
            fields.insert(key.into(), json!(text));
        }
    }
}
