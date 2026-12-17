use super::*;
const NAMES: [&str; 11] = [
    "name",
    "module",
    "path",
    "function",
    "type",
    "return_type",
    "declarator",
    "left",
    "right",
    "object",
    "attribute",
];

pub(super) fn collect(
    node: Node<'_>,
    source_bytes: &[u8],
    fields: &mut BTreeMap<String, Value>,
    field_types: &mut Map<String, Value>,
    field_descendant_types: &mut Map<String, Value>,
) {
    for field_name in NAMES {
        let Some(child) = node.child_by_field_name(field_name) else {
            continue;
        };
        field_types.insert(field_name.to_string(), json!(child.kind()));
        field_descendant_types.insert(
            field_name.to_string(),
            json!(node_types(child).into_iter().collect::<Vec<_>>()),
        );
        if field_name != "declarator" {
            if let Some(label) = node_text(child, source_bytes).map(|value| clean_label(&value)) {
                if !label.is_empty() {
                    fields.insert(field_name.to_string(), json!(label));
                }
            }
        }
    }
}
