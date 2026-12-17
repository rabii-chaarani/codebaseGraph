use super::*;
pub(crate) fn metadata_to_yaml(metadata: &AgentMemoryMetadata) -> Result<YamlValue, String> {
    yaml_serde::to_value(metadata)
        .map_err(|error| format!("memory metadata could not be serialized: {error}"))
}

pub(crate) fn metadata_from_value(
    value: &serde_json::Value,
) -> Result<AgentMemoryMetadata, String> {
    let metadata = serde_json::from_value::<AgentMemoryMetadata>(value.clone())
        .map_err(|_| "agent memory metadata is malformed".to_string())?;
    validation::validate_metadata(&metadata)?;
    Ok(metadata)
}
