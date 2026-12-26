use super::*;
pub(in crate::syntax_materializer) fn metadata_object_label(
    object: &Map<String, Value>,
) -> Option<String> {
    [
        "name",
        "id",
        "arg",
        "attr",
        "module",
        "value",
        "path",
        "function",
        "type",
        "return_type",
        "declarator",
    ]
    .into_iter()
    .filter_map(|key| object.get(key).and_then(metadata_value_label))
    .find(|label| !label.is_empty())
}
