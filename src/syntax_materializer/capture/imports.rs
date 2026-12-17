use super::*;
pub(in crate::syntax_materializer) fn import_label(node: TreeNodeRef<'_>) -> Option<String> {
    let module = json_field_label(node, "module").unwrap_or_default();
    let names = node
        .field_value("names")
        .and_then(|value| value.as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| json_value_label(&item))
        .filter(|label| !label.is_empty())
        .collect::<Vec<_>>();
    if !module.is_empty() && !names.is_empty() {
        Some(
            names
                .into_iter()
                .map(|name| format!("{module}.{name}"))
                .collect::<Vec<_>>()
                .join(", "),
        )
    } else if !module.is_empty() {
        Some(module)
    } else if !names.is_empty() {
        Some(names.join(", "))
    } else {
        None
    }
}
