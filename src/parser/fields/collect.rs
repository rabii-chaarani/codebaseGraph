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
    types: &mut FieldTypes,
) {
    for field_name in NAMES {
        let Some(child) = node.child_by_field_name(field_name) else {
            continue;
        };
        types::record(types, field_name, child);
        if field_name != "declarator" {
            if let Some(label) = node_text(child, source_bytes).map(|value| clean_label(&value)) {
                if !label.is_empty() {
                    fields.insert(field_name.to_string(), json!(label));
                }
            }
        }
    }
}
