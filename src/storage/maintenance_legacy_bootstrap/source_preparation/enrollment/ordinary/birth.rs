mod fresh;
mod saved;

use super::request::Request;
use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::{PreparedLegacyScope, PreparedSourceBirth};
use crate::storage::maintenance_legacy_guard::SourceCreationCapsule;

pub(super) fn prepare(
    prepared: &mut PreparedLegacyScope,
    root: &RootedDirectory,
    saved: Option<SourceCreationCapsule>,
    request: Option<Request>,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let capsule = match (saved, request) {
        (Some(capsule), _) => saved::verify(prepared, capsule)?,
        (None, Some(request)) => fresh::create(prepared, root.identity(), &request)?,
        (None, None) => return Ok(()),
    };
    prepared.birth = Some(PreparedSourceBirth::prepare(
        &prepared.location.root,
        &prepared.paths.controls,
        capsule,
        memory,
    )?);
    Ok(())
}
