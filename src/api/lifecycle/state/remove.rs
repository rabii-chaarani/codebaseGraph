use super::*;
pub(super) fn remove_exact_path_with_metadata(
    path: &Path,
    metadata: &fs::Metadata,
) -> std::io::Result<()> {
    let file_type = metadata.file_type();
    if file_type.is_symlink() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("refusing to remove symlink {}", path.display()),
        ));
    }
    if file_type.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let child = entry.path();
            let child_metadata = fs::symlink_metadata(&child)?;
            remove_exact_path_with_metadata(&child, &child_metadata)?;
        }
        fs::remove_dir(path)
    } else {
        fs::remove_file(path)
    }
}
