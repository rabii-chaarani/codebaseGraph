use super::*;
pub(super) fn memory_frontmatter(
    concept: &crate::model::Concept,
    extensions: BTreeMap<String, yaml_serde::Value>,
) -> PageFrontmatter {
    PageFrontmatter {
        concept_type: concept.concept_type.clone(),
        title: concept.title.clone(),
        description: concept.description.clone(),
        resource: concept.resource.clone(),
        tags: concept.tags.clone(),
        timestamp: concept.timestamp.clone(),
        extensions,
    }
}
