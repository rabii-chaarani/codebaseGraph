//! Only reached after checked syntax publication under the destination
//! writer(s). An inability to prove eligibility leaves cleanup pending.
use super::retirement::{invalid, Pair};
use crate::storage::{
    locks::{path_identity, try_open_existing_locked, LockMode, LockedFile, RootedDirectory},
    maintenance::{
        collection::budget::CleanupMemory,
        lifecycle::admission::{prepare_target_binding, PreparedTargetBinding},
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
    target: &crate::storage::inventory::MaintenanceTarget,
    memory: &CleanupMemory,
    db: &Path,
    manifest: &Path,
    direct_authorized: bool,
    generation: &str,
) -> Result<bool> {
    let repo = &target.repository_root;
    let managed = target.storage_root.as_deref();
    let layout = DirectLayout::new(db, manifest);
    let direct = present(db)? || present(manifest)? || present(&layout.journal_path())?;
    if !direct && managed.is_none() {
        return Ok(false);
    }
    if present(&layout.journal_path())? {
        return Ok(true);
    }
    let syntax = repo.join(".codebaseGraph/syntax-v6");
    let guard = Disposal::open(&syntax, generation, target, memory);
    #[cfg(test)]
    if let Err(error) = &guard {
        eprintln!("retirement guard: {error:?}");
    }
    let mut guard = guard?;
    let mut pending = direct
        && (!direct_authorized
            || cleanup_pending(direct::retire(repo, &layout, &mut guard, memory)));
    if let Some(root) = managed {
        pending |= cleanup_pending(retire_managed(root, &mut guard, memory));
    }
    Ok(pending)
}

fn cleanup_pending(result: Result<bool>) -> bool {
    #[cfg(test)]
    if let Err(error) = &result {
        eprintln!("retirement deferred: {error:?}");
    }
    result.unwrap_or(true)
}

pub(super) struct Disposal<'a> {
    writer: Writer<'a>,
    generation: &'a str,
    binding: PreparedTargetBinding,
}

impl<'a> Disposal<'a> {
    fn open(
        syntax: &'a Path,
        generation: &'a str,
        target: &crate::storage::inventory::MaintenanceTarget,
        memory: &CleanupMemory,
    ) -> Result<Self> {
        let mut guard = Self {
            writer: Writer::for_cleanup(syntax)?,
            generation,
            binding: prepare_target_binding(target, memory)
                .map_err(|_| invalid("unbound retirement target"))?,
        };
        guard.verify()?;
        Ok(guard)
    }
    pub(super) fn verify(&mut self) -> Result<()> {
        if !matches!(self.binding.is_current(), Ok(true)) {
            return Err(invalid("retirement target changed"));
        }
        self.writer.verify_successor(self.generation)
    }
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
