use super::*;
pub(super) fn explicit_concept(
    bundle_id: &str,
    concept_id: &str,
    ids: &BTreeSet<String>,
    raw_path: &str,
) -> Result<ResolvedTarget, ResolvePathError> {
    let target = concept_target(bundle_id, concept_id);
    if ids.contains(concept_id) {
        return Ok(target);
    }
    Err(ResolvePathError::Broken {
        target: Some(target),
        message: format!("link `{raw_path}` points to missing concept `{concept_id}`"),
    })
}
pub(super) fn implicit_target(
    bundle_id: &str,
    normalized: &str,
    dirs: &BTreeSet<String>,
    raw_path: &str,
) -> Result<ResolvedTarget, ResolvePathError> {
    if dirs.contains(normalized) {
        return Ok(directory_target(bundle_id, normalized));
    }
    if raw_path.ends_with('/') {
        return Err(ResolvePathError::Broken {
            target: Some(directory_target(bundle_id, normalized)),
            message: format!("link `{raw_path}` points to missing directory `{normalized}`"),
        });
    }
    Err(ResolvePathError::Broken {
        target: Some(concept_target(bundle_id, normalized)),
        message: format!("link `{raw_path}` points to missing target `{normalized}`"),
    })
}
