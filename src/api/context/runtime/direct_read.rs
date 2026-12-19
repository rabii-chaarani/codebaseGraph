use super::*;
pub(super) fn resolve_direct_read(
    db_path: &Path,
    manifest_path: &Path,
) -> Result<Option<Arc<WriterLease>>, String> {
    let layout = DirectLayout::new(db_path, manifest_path);
    let store = DirectStore::new(layout.clone()).map_err(|error| error.to_string())?;
    store
        .ensure_not_retired()
        .map_err(|error| error.to_string())?;
    if !db_path.exists()
        && !manifest_path.exists()
        && !layout.journal_path().exists()
        && !layout.db_candidate_path().exists()
        && !layout.manifest_candidate_path().exists()
    {
        return Ok(None);
    }
    if crate::api::graph_read::session::coordinated() {
        store.coordinated_read()
    } else {
        store.begin_read()
    }
    .map(Arc::new)
    .map(Some)
    .map_err(|error| format!("failed to recover direct graph publication: {error}"))
}
