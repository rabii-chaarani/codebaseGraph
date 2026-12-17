type ProjectionFields = serde_json::Map<String, serde_json::Value>;
pub(super) fn prepend(previous: &mut ProjectionFields, projected: &mut ProjectionFields) {
    for field in ["errors", "reasons"] {
        if let Some(serde_json::Value::Array(mut values)) = previous.remove(field) {
            if field == "reasons" {
                values.retain(|value| {
                    value.as_str() != Some("artifact_collection_requires_owned_maintenance")
                });
            }
            if let Some(serde_json::Value::Array(current)) = projected.get_mut(field) {
                values.append(current);
                *current = values;
            }
        }
    }
}
