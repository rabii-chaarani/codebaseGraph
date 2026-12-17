use super::*;
pub(super) fn apply(node: Node<'_>, source_bytes: &[u8], fields: &mut BTreeMap<String, Value>) {
    let node_type = node.kind();
    if matches!(
        node_type,
        "use_declaration"
            | "import_declaration"
            | "preproc_include"
            | "use_statement"
            | "module_field_import"
    ) {
        let module = if node_type == "module_field_import" {
            wat_import_parts(node, source_bytes).0
        } else {
            import_module(node, source_bytes)
        };
        if !module.is_empty() {
            fields.insert("module".to_string(), json!(module));
        }
    }
    if node_type == "module_field_import" {
        let imported_name = wat_import_parts(node, source_bytes).1;
        if !imported_name.is_empty() {
            fields.insert(
                "names".to_string(),
                json!([{"type": "alias", "name": imported_name}]),
            );
        }
    }
}
