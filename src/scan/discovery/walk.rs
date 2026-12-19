use super::{Files, NativeError, Path, ProfileSet, SourceSelection};
mod entries;
use entries::entries;

pub(super) fn collect(
    root: &Path,
    selection: &SourceSelection<'_>,
    profiles: &ProfileSet,
    probe: Option<&dyn Fn() -> bool>,
) -> Result<Files, NativeError> {
    let mut files = Files::default();
    for entry in entries(root, selection) {
        if probe.is_some_and(|cancelled| cancelled()) {
            return Err(NativeError::InvalidInput(
                "materialization_cancelled".into(),
            ));
        }
        let entry = entry.map_err(|error| NativeError::InvalidInput(error.to_string()))?;
        if entry.file_type().is_file() {
            files.record(
                entry.path(),
                relative_path(entry.path(), root)?,
                selection,
                profiles,
                probe,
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
