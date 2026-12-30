use super::*;
use crate::storage::direct::DirectStore;
use crate::storage::locks::{file_identity, path_identity, RootedDirectory};

// Unsupported native names or roots cannot authorize optional cleanup.
// Retain a handle so even a recycled directory number cannot match.
pub(in crate::storage::direct::session) fn admit(
    store: &DirectStore,
) -> Option<std::sync::Arc<CandidateReservation>> {
    let parent = store.layout.db_path().parent()?;
    let root = RootedDirectory::open_readonly_root(parent, path_identity(parent).ok()?).ok()?;
    if !reservation::vacant(&root, &store.layout.db_candidate_path())
        || !reservation::vacant(&root, &store.checkpoint_path())
    {
        return None;
    }
    Some(std::sync::Arc::new(CandidateReservation {
        parent: root.pin_handle().ok()?,
        path: store.layout.db_candidate_path(),
        database: Default::default(),
    }))
}

impl CandidateReservation {
    /// Reopen relative to the original parent identity, even if an ancestor
    /// has been renamed or replaced since this build started.
    pub(super) fn root(&self) -> Result<RootedDirectory, NativeError> {
        let parent = self.path.parent().ok_or_else(unbound)?;
        let identity = file_identity(&self.parent)?;
        RootedDirectory::open(parent, identity).map_err(NativeError::from)
    }
}
