use super::*;
fn memory(
    entry: &crate::bundle::BundleEntry,
    frontmatter: &crate::bundle::DocumentFrontmatter,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let valid = frontmatter
        .extensions
        .get(AGENT_MEMORY_EXTENSION)
        .ok_or_else(|| "agent_memory extension is missing".to_string())
        .and_then(metadata_from_value)
        .and_then(|metadata| check_path(&entry.source_path, metadata.kind.path_segment()));
    if let Err(message) = valid {
        diagnostics.push(Diagnostic::warning(
            "recommended_agent_memory_invalid",
            entry.source_path.clone(),
            frontmatter.line_for(AGENT_MEMORY_EXTENSION).or(Some(1)),
            message,
        ));
    }
}

pub(super) fn check_path(source: &str, kind: &str) -> Result<(), String> {
    let prefix = format!("memory/{kind}/");
    let memory_id = source
        .strip_prefix(&prefix)
        .and_then(|path| path.strip_suffix(".md"))
        .filter(|path| !path.contains('/'))
        .ok_or_else(|| "source path does not match the declared memory kind".to_string())?;
    validate_memory_id(memory_id)
}
pub(super) fn concept(entry: &crate::bundle::BundleEntry, diagnostics: &mut Vec<Diagnostic>) {
    let Some(frontmatter) = entry.frontmatter() else {
        return;
    };
    if frontmatter.fields.title.is_none() {
        diagnostics.push(Diagnostic::warning(
            "recommended_title_missing",
            entry.source_path.clone(),
            frontmatter.line_for("type").or(Some(1)),
            "recommended profile expects concept documents to declare a title",
        ));
    }
    if frontmatter.fields.description.is_none() {
        diagnostics.push(Diagnostic::warning(
            "recommended_description_missing",
            entry.source_path.clone(),
            frontmatter.line_for("type").or(Some(1)),
            "recommended profile expects concept documents to declare a description",
        ));
    }
    if frontmatter.fields.type_name.as_deref() == Some(AGENT_MEMORY_TYPE) {
        memory(entry, frontmatter, diagnostics);
    }
}
