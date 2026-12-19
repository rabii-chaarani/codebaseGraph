use super::*;
pub(super) fn begin(
    storage_root: PathBuf,
    intent: MaterializationIntent,
) -> Result<StorageExecution, String> {
    let store = GraphStorage::managed(storage_root);
    let session = match intent {
        MaterializationIntent::Refresh => store.begin_refresh(),
        MaterializationIntent::ExplicitBuild => store.begin_write(),
    }
    .map_err(|error| format!("failed to create managed write session: {error}"))?;
    let previous_manifest = match session
        .base_manifest_path()
        .map_err(|error| error.to_string())?
    {
        Some(path) if path.exists() => Some(read_manifest(&path)?),
        _ => None,
    };
    Ok(StorageExecution::Managed {
        artifact_root: store.layout().artifacts_root(),
        session,
        previous_manifest,
        store,
    })
}
