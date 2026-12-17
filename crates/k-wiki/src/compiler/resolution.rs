use super::*;
pub(super) fn resolve_target_path(
    bundle_id: &str,
    source_directory: &str,
    raw_path: &str,
    concept_ids: &BTreeSet<String>,
    directory_paths: &BTreeSet<String>,
) -> Result<ResolvedTarget, ResolvePathError> {
    let path = normalize_link_path(source_directory, raw_path)?;
    if path.is_empty() {
        return Ok(directory_target(bundle_id, ""));
    }
    if matches!(path.rsplit('/').next(), Some("index.md" | "log.md")) {
        return Ok(directory_target(
            bundle_id,
            &reserved_document_directory(&path),
        ));
    }
    if let Some(id) = path.strip_suffix(".md") {
        return explicit_concept(bundle_id, id, concept_ids, raw_path);
    }
    if concept_ids.contains(&path) {
        return Ok(concept_target(bundle_id, &path));
    }
    implicit_target(bundle_id, &path, directory_paths, raw_path)
}
