use super::*;
pub(super) fn add_python_import_fields(
    node: Node<'_>,
    source_bytes: &[u8],
    fields: &mut BTreeMap<String, Value>,
) {
    let text = node_text(node, source_bytes)
        .map(|value| clean_label(&value))
        .unwrap_or_default();

    let names = if node.kind() == "import_from_statement" {
        let Some((module, names)) = text
            .strip_prefix("from ")
            .and_then(|rest| rest.split_once(" import "))
        else {
            return;
        };
        if !module.trim().is_empty() {
            fields.insert("module".into(), json!(module.trim()));
        }
        names
    } else if let Some(names) = text.strip_prefix("import ") {
        names
    } else {
        return;
    };
    let names = aliases(names);
    if !names.is_empty() {
        fields.insert("names".into(), Value::Array(names));
    }
}
pub(super) fn aliases(names: &str) -> Vec<Value> {
    names.split(',').filter_map(import_alias_json).collect()
}
fn import_alias_json(raw_name: &str) -> Option<Value> {
    let name = raw_name
        .trim()
        .split_once(" as ")
        .map(|(left, _)| left)
        .unwrap_or_else(|| raw_name.trim())
        .trim();
    if name.is_empty() {
        None
    } else {
        Some(json!({"type": "alias", "name": name}))
    }
}
