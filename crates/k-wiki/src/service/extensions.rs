use super::*;
pub(super) fn extensions(
    concept: &crate::model::Concept,
    metadata: &AgentMemoryMetadata,
) -> Result<BTreeMap<String, yaml_serde::Value>, WikiApiError> {
    let mut extensions = concept
        .extensions
        .iter()
        .map(|(key, value)| {
            yaml_serde::to_value(value)
                .map(|value| (key.clone(), value))
                .map_err(|_| {
                    WikiApiError::new(
                        "invalid_memory_metadata",
                        "memory extensions could not be serialized",
                    )
                })
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    extensions.insert(
        AGENT_MEMORY_EXTENSION.into(),
        metadata_to_yaml(metadata)
            .map_err(|message| memory_error("invalid_memory_metadata", message))?,
    );
    Ok(extensions)
}
