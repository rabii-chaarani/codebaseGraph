use super::{Files, NativeError, Path, ProfileSet, SourceSelection};
use walkdir::WalkDir;

pub(super) fn collect(
    root: &Path,
    selection: &SourceSelection<'_>,
    profiles: &ProfileSet,
) -> Result<Files, NativeError> {
    let walker = WalkDir::new(root)
        .min_depth(1)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| {
            !entry.file_type().is_dir()
                || relative_path(entry.path(), root)
                    .is_ok_and(|path| selection.should_descend(&path))
        });
    let mut files = Files::default();
    for entry in walker {
        let entry = entry.map_err(|error| NativeError::InvalidInput(error.to_string()))?;
        if entry.file_type().is_file() {
            files.record(
                entry.path(),
                relative_path(entry.path(), root)?,
                selection,
                profiles,
            )?;
        }
    }
    Ok(files)
}

fn relative_path(path: &Path, source_root: &Path) -> Result<String, NativeError> {
    Ok(path
        .strip_prefix(source_root)
        .map_err(|error| NativeError::InvalidInput(error.to_string()))?
        .to_string_lossy()
        .replace('\\', "/"))
}
