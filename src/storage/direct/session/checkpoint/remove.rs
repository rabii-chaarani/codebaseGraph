use super::binding::name;
use super::*;
use crate::storage::direct::DirectStore;
use crate::storage::locks::file_identity;

pub(super) fn discard(store: &DirectStore, bound: binding::Bound) -> Result<(), NativeError> {
    store.require_unjournaled()?;
    store.ensure_publication_registry_empty()?;
    let parent = store.layout.db_path().parent().ok_or_else(unbound)?;
    recheck::recheck(
        &bound.root,
        parent,
        &store.layout.db_candidate_path(),
        &bound.db,
    )?;
    let identity = file_identity(&bound.wal)?;
    bound
        .root
        .unlink_file(name(&store.checkpoint_path()), identity)?;
    bound.root.sync_namespace()?;
    Ok(())
}
