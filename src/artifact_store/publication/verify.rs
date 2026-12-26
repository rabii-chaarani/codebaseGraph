use super::*;

pub(super) fn current(
    root_path: &Path,
    root: &RootedDirectory,
    prefix_name: &[u8],
    prefix: &RootedDirectory,
) -> Result<(), NativeError> {
    if !publication_parent_is_current(root_path, root, prefix_name, prefix)? {
        return Err(NativeError::InvalidInput(
            "artifact_publication_parent_changed".into(),
        ));
    }
    Ok(())
}
