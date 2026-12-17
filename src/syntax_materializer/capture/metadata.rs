use super::*;
pub(in crate::syntax_materializer) fn parser_like_metadata_capture(
    node: TreeNodeRef<'_>,
    field_name: &str,
) -> Option<Capture> {
    let metadata = node.field_value(field_name)?;
    let object = metadata.as_object()?;
    let node_type_value = object.get("type")?;
    let node_type = metadata_value_label(node_type_value)?;
    if node_type.is_empty() {
        return None;
    }
    let label = metadata_object_label(object).unwrap_or_else(|| node_type.clone());
    Some(Capture {
        capture_name: String::new(),
        node_type,
        text: label.clone(),
        label,
        line_start: None,
        line_end: None,
        byte_start: None,
        byte_end: None,
        fields: object.keys().cloned().collect(),
    })
}
