use super::*;
pub(super) fn load(state_path: &Path) -> Result<serde_json::Value, String> {
    let metadata = fs::symlink_metadata(state_path)
        .map_err(|error| format!("failed to inspect materialization worker state: {error}"))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!(
            "materialization worker state must be a real file: {}",
            state_path.display()
        ));
    }
    serde_json::from_reader(BufReader::new(
        File::open(state_path).map_err(containment_unknown_error)?,
    ))
    .map_err(containment_unknown_error)
}
