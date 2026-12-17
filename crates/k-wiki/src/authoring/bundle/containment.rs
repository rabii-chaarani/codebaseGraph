use super::*;
pub(super) fn resolve_path_within_root(
    root: &Path,
    relative_path: &str,
    reject_final_symlink: bool,
) -> Result<PathBuf, AuthoringError> {
    let mut current = root.to_path_buf();
    let mut components = Path::new(relative_path).components().peekable();
    while let Some(component) = components.next() {
        let Component::Normal(name) = component else {
            return Err(AuthoringError::path_outside_repository(relative_path));
        };
        current.push(name);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                let reject = reject_final_symlink && components.peek().is_none();
                symlink::check(root, &current, relative_path, reject)?;
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(AuthoringError::io("inspect path", relative_path, error));
            }
        }
    }
    Ok(current)
}
