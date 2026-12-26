use super::*;
pub(super) fn resolve(root: &Path) -> io::Result<PathBuf> {
    let canonical_root = fs::canonicalize(root).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "could not resolve bundle root: {}",
                io_error_category(&error)
            ),
        )
    })?;
    if !canonical_root.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "bundle root is not a directory",
        ));
    }

    Ok(canonical_root)
}
pub(super) fn empty(canonical_root: PathBuf) -> LoadedBundle {
    LoadedBundle {
        id: canonical_root
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("bundle")
            .to_owned(),
        root_path: canonical_root,
        title: None,
        okf_version: None,
        entries: Vec::new(),
        diagnostics: Vec::new(),
    }
}
