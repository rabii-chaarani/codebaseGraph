use super::*;
pub(super) fn apply(node: Node<'_>, source_bytes: &[u8], fields: &mut BTreeMap<String, Value>) {
    let node_type = node.kind();
    if matches!(node_type, "module_field_export" | "export") {
        let name = direct_named_child_text(node, source_bytes, &["string"]);
        let name = strip_import_delimiters(&name);
        if !name.is_empty() {
            fields.insert("name".to_string(), json!(name));
        }
    }
    if node_type == "plain_instr" {
        let instruction = direct_named_child_text(node, source_bytes, &["instr_name"]);
        if matches!(instruction.as_str(), "call" | "return_call") {
            let function = direct_named_child_text(node, source_bytes, &["identifier", "uinteger"]);
            if !function.is_empty() {
                fields.insert("function".to_string(), json!(function));
            }
        }
    }
    if matches!(node_type, "call_expression" | "subroutine_call")
        && !fields.contains_key("function")
    {
        let function = first_descendant_text(node, source_bytes, &["identifier", "name"]);
        if !function.is_empty() {
            fields.insert("function".to_string(), json!(function));
        }
    }
}
