use super::*;
pub(super) fn apply(node: Node<'_>, source_bytes: &[u8], fields: &mut BTreeMap<String, Value>) {
    let (module, imported_name) = match node.kind() {
        "module_field_import" => wat_import_parts(node, source_bytes),
        "use_declaration" | "import_declaration" | "preproc_include" | "use_statement" => {
            (import_module(node, source_bytes), String::new())
        }
        _ => return,
    };
    if !module.is_empty() {
        fields.insert("module".to_string(), json!(module));
    }
    if !imported_name.is_empty() {
        fields.insert(
            "names".to_string(),
            json!([{"type": "alias", "name": imported_name}]),
        );
    }
}
