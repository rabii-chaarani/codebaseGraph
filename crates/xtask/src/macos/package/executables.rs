use std::{
    fs,
    path::{Path, PathBuf},
};

pub(in crate::macos) fn executable_paths(package: &Path) -> Result<(PathBuf, PathBuf), String> {
    if !package.is_dir() {
        return Err(format!(
            "macOS package directory is missing: {}",
            package.display()
        ));
    }
    let graph = package.join("codebase-graph");
    let wiki = package.join("k-wiki");
    for path in [&graph, &wiki] {
        let metadata = fs::symlink_metadata(path).map_err(|error| {
            format!(
                "missing staged macOS executable {}: {error}",
                path.display()
            )
        })?;
        if !metadata.file_type().is_file() || metadata.len() == 0 {
            return Err(format!(
                "staged macOS executable is invalid: {}",
                path.display()
            ));
        }
    }
    Ok((graph, wiki))
}
