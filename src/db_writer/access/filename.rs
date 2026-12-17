use super::*;
pub(super) fn filename(db_path: &Path, spelling: &str) -> Result<(), NativeError> {
    if db_path
        .components()
        .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(NativeError::InvalidInput(
            "database_path_parent_traversal_unsupported".into(),
        ));
    }
    // A terminal separator or '/.' denotes a directory to the native opener.
    // Do not normalize it into a different, valid database filename.
    if spelling.ends_with('/') || spelling.ends_with("/.") || spelling == "." {
        return Err(NativeError::InvalidInput(
            "database_path_requires_file_name".into(),
        ));
    }
    Ok(())
}
