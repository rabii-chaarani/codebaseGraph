use super::*;
pub(super) fn publication_parent_is_current(
    root_path: &Path,
    root: &RootedDirectory,
    prefix_name: &[u8],
    prefix: &RootedDirectory,
) -> Result<bool, NativeError> {
    Ok(path_identity(root_path)? == root.identity()
        && root.open_directory(prefix_name)?.identity() == prefix.identity())
}
