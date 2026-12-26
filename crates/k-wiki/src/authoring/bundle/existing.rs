use super::*;
pub(super) fn read(
    resolved: &ResolvedPageTarget,
    request: &PopulatePageRequest,
) -> Result<String, AuthoringError> {
    if !resolved.absolute_path.exists() {
        return Err(AuthoringError::concept_not_found(&resolved.display_path));
    }

    let metadata = fs::symlink_metadata(&resolved.absolute_path).map_err(|error| {
        AuthoringError::io("inspect existing concept", &resolved.display_path, error)
    })?;
    if metadata.file_type().is_symlink() {
        return Err(AuthoringError::path_outside_repository(
            &resolved.display_path,
        ));
    }

    let existing = fs::read_to_string(&resolved.absolute_path)
        .map_err(|error| AuthoringError::io("read concept", &resolved.display_path, error))?;
    let existing_hash = content_hash(existing.as_bytes());
    if let Some(expected) = request.expected_content_hash.as_deref() {
        if expected != existing_hash {
            return Err(AuthoringError::write_conflict(&resolved.display_path));
        }
    }
    Ok(existing)
}
