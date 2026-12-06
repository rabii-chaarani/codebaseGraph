mod fresh;
mod saved;

use super::super::capsule;
use super::Request;
use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::{
    PreparedLegacyStagingScope, PreparedSourceBirth,
};
use crate::storage::maintenance_legacy_guard::STAGING_STATE;

pub(super) fn prepare(
    prepared: &mut PreparedLegacyStagingScope,
    request: Option<Request>,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let root = RootedDirectory::open_readonly_root(&prepared.root, prepared.root_stamp.identity())?;
    let state = root.open_readonly_file(STAGING_STATE);
    let capsule = match (capsule::read(&root, state)?, request) {
        (Some(capsule), _) => saved::verify(prepared, capsule)?,
        (None, Some(request)) => fresh::create(prepared, root.identity(), request),
        (None, None) => return Ok(()),
    };
    prepared.birth = Some(PreparedSourceBirth::prepare(
        &prepared.root,
        &prepared.paths,
        capsule,
        memory,
    )?);
    Ok(())
}
