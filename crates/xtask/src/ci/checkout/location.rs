use std::path::Path;
pub(super) fn check(root: &Path, relative: &str) -> Result<(), String> {
    let mut path = root.to_path_buf();
    let components: Vec<_> = Path::new(relative).components().collect();
    for (index, component) in components.iter().enumerate() {
        path.push(component.as_os_str());
        let metadata = std::fs::symlink_metadata(&path)
            .map_err(|_| format!("required release metadata is unavailable: {relative}"))?;
        let leaf = index + 1 == components.len();
        if metadata.file_type().is_symlink()
            || if leaf {
                !metadata.is_file()
            } else {
                !metadata.is_dir()
            }
        {
            return Err(format!(
                "required release metadata is not a regular tracked file: {relative}"
            ));
        }
        let canonical = std::fs::canonicalize(&path)
            .map_err(|_| format!("required release metadata is unavailable: {relative}"))?;
        if !canonical.starts_with(root) {
            return Err(format!(
                "required release metadata escapes the source checkout: {relative}"
            ));
        }
    }
    Ok(())
}
