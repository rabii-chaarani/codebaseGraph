use super::*;
pub(super) fn prepare<'a>(
    request: &'a LadybugWritePhaseRequest,
    registry_root: Option<&'a Path>,
) -> Result<&'a Path, NativeError> {
    let parent = match registry_root {
        Some(root) => root,
        None => request.db_path.parent().ok_or_else(|| {
            NativeError::InvalidInput(format!(
                "candidate database path has no parent: {}",
                request.db_path.display()
            ))
        })?,
    };
    fs::create_dir_all(parent)?;
    Ok(parent)
}
