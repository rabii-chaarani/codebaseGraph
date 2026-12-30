use super::StorageExecution;
use std::path::PathBuf;
pub(super) fn paths(execution: &StorageExecution) -> Option<(PathBuf, PathBuf)> {
    match execution {
        StorageExecution::Direct {
            db_path,
            manifest_path,
            ..
        } => Some((db_path.clone(), manifest_path.clone())),
        StorageExecution::Managed { store, session, .. } => {
            let generation = store
                .layout()
                .generation(&session.base_generation.as_ref()?.generation_id)
                .ok()?;
            Some((generation.db_path(), generation.manifest_path()))
        }
    }
}
