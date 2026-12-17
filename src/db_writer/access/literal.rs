use super::*;

pub(super) fn check(db_path: &Path) -> Result<&str, NativeError> {
    let spelling = db_path
        .to_str()
        .ok_or_else(|| NativeError::InvalidInput("database_path_not_utf8".into()))?;
    if spelling.is_empty()
        || spelling.contains('\0')
        || spelling == ":memory:"
        || spelling.starts_with('~')
    {
        return Err(NativeError::InvalidInput(
            "database_path_requires_literal_disk_resource".into(),
        ));
    }
    Ok(spelling)
}
