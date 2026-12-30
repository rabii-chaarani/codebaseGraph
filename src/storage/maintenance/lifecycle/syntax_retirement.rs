//! Only reached after checked syntax publication under the destination
//! writer(s). An inability to prove eligibility leaves cleanup pending.
use super::retirement::{invalid, Pair};
use crate::storage::{
    locks::{path_identity, try_open_existing_locked, LockMode, LockedFile, RootedDirectory},
    maintenance::{
        collection::budget::CleanupMemory,
        lifecycle::{
            generations::retire_managed,
            ownership::{
                database_lock_path, observe_reference_epoch, EpochObservation, ReferenceDomain,
                ReferenceEpoch, ReferenceMutation,
            },
        },
        MAINTENANCE_MEMORY_BYTES,
    },
    syntax::Writer,
};
use crate::{error::NativeError, storage::layout::direct::DirectLayout};
use std::{io::ErrorKind, path::Path};

mod association;
mod direct;
#[cfg(test)]
mod tests;
pub(crate) use direct::retirement_started;
type Result<T> = std::result::Result<T, NativeError>;

pub(crate) fn retire_syntax_legacy(
    repo: &Path,
    managed: Option<&Path>,
    db: &Path,
    manifest: &Path,
) -> Result<bool> {
    let layout = DirectLayout::new(db, manifest);
    let direct = present(db)? || present(manifest)? || present(&layout.journal_path())?;
    let state = repo.join(".codebaseGraph");
    let syntax = state.join("syntax-v6");
    if !direct && managed.is_none() {
        return Ok(false);
    }
    if present(&layout.journal_path())? {
        return Ok(true);
    }
    let Ok(writer) = Writer::for_cleanup(&syntax) else {
        return Ok(true);
    };
    if writer.retirement_ready().is_err() {
        return Ok(true);
    }
    let memory = CleanupMemory::new(MAINTENANCE_MEMORY_BYTES)
        .map_err(|_| invalid("retirement budget unavailable"))?;
    let mut pending = direct && direct::retire(repo, &layout, &writer, &memory).unwrap_or(true);
    if let Some(root) = managed {
        pending |= retire_managed(root, &writer, &memory).unwrap_or(true);
    }
    Ok(pending)
}

pub(in crate::storage::maintenance::lifecycle) fn present(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

pub(in crate::storage::maintenance::lifecycle) fn exclusive(path: &Path) -> Result<LockedFile> {
    try_open_existing_locked(path, LockMode::Exclusive)?
        .ok_or_else(|| invalid("legacy reader remains protected"))
}

pub(in crate::storage::maintenance::lifecycle) fn begin(
    domain: &ReferenceDomain,
    epoch: &ReferenceEpoch,
) -> Result<ReferenceMutation<'static>> {
    let mutation = ReferenceMutation::try_begin_retirement(domain, epoch)?
        .ok_or_else(|| invalid("legacy reference domain busy"))?;
    if mutation.artifact_root_producer_capability()?.is_none() {
        return Err(invalid("legacy reference domain unverified"));
    }
    Ok(mutation)
}
