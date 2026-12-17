use super::*;
pub(crate) fn memory_page_path(kind: MemoryKind, memory_id: &str) -> String {
    format!("memory/{}/{memory_id}.md", kind.path_segment())
}

pub(crate) fn validate_memory_id(memory_id: &str) -> Result<(), String> {
    if memory_id.is_empty()
        || !memory_id.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
    {
        return Err(
            "memory_id must contain only ASCII letters, digits, hyphens, or underscores".into(),
        );
    }
    Ok(())
}

pub(super) fn memory_id_from_concept(
    concept: &Concept,
    kind: MemoryKind,
) -> Result<String, String> {
    let prefix = format!("memory/{}/", kind.path_segment());
    concept
        .id
        .strip_prefix(&prefix)
        .filter(|memory_id| !memory_id.is_empty() && !memory_id.contains('/'))
        .map(str::to_string)
        .ok_or_else(|| "agent memory identity does not match its kind".to_string())
}
