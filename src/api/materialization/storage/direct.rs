use super::*;
pub(super) fn begin(
    runtime: crate::api::context::RepoRuntime,
    explicit_rebuild: bool,
) -> Result<StorageExecution, String> {
    let layout = DirectLayout::new(runtime.db_path.clone(), runtime.manifest_path.clone());
    let artifact_root = layout.artifact_root_path();
    let store = DirectStore::new(layout.clone())
        .map_err(|error| format!("failed to prepare direct storage target: {error}"))?;
    let session = if explicit_rebuild {
        store.begin_write_explicit_rebuild()
    } else {
        store.begin_write()
    }
    .map_err(|error| format!("failed to create direct write session: {error}"))?;
    let previous_manifest = if runtime.manifest_path.exists() {
        Some(read_manifest(&runtime.manifest_path)?)
    } else {
        None
    };
    let workspace = workspace::stage(&layout, &runtime.state_dir, &session)?;
    Ok(StorageExecution::Direct {
        db_path: runtime.db_path,
        manifest_path: runtime.manifest_path,
        artifact_root,
        session,
        workspace,
        previous_manifest,
    })
}
