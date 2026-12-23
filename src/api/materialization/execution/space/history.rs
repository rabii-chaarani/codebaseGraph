use super::part::part;
use super::paths::paths;
use super::{policy::Part, StorageExecution};
use crate::storage::layout::sidecars::DIRECT_DB_SIDECAR_SUFFIXES;

pub(super) fn previous(execution: &StorageExecution) -> Option<Vec<Part>> {
    let previous = execution.previous_manifest().as_ref()?;
    let (database, manifest) = paths(execution)?;
    let mut parts = vec![part(&database)?, part(&manifest)?];
    if let Some(search) = &previous.search_backend {
        for &suffix in DIRECT_DB_SIDECAR_SUFFIXES
            .iter()
            .filter(|s| s.starts_with("search."))
        {
            search.files.get(suffix)?;
            parts.push(part(&crate::search_index::sidecar_path(&database, suffix))?);
        }
    }
    Some(parts)
}
