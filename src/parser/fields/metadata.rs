use super::*;
pub(super) fn augment_field_metadata(
    node: Node<'_>,
    source_bytes: &[u8],
    fields: &mut BTreeMap<String, Value>,
    types: &mut FieldTypes,
) {
    let node_type = node.kind();
    if !fields.contains_key("name") {
        let name = derived_name(node, source_bytes);
        if !name.is_empty() {
            fields.insert("name".to_string(), json!(name));
        }
    }

    modules::apply(node, source_bytes, fields);
    calls::apply(node, source_bytes, fields);
    if node_type == "type_declaration" {
        record_type(node, types);
    }
    if matches!(node_type, "import_statement" | "import_from_statement") {
        add_python_import_fields(node, source_bytes, fields);
    }

    labels::apply(node, source_bytes, fields);
    literals::apply(node, source_bytes, fields);
}
fn record_type(node: Node<'_>, types: &mut FieldTypes) {
    let type_child = first_descendant(node, &["type_spec"])
        .and_then(|type_spec| type_spec.child_by_field_name("type"));
    if let Some(type_child) = type_child {
        types::record(types, "type", type_child);
    }
}
