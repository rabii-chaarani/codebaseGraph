use std::fs;

use super::super::{ArtifactUseLease, ReferenceBirth, REFERENCE_EPOCH_FILE};
use crate::error::NativeError;

mod authority;
mod controls;
mod publish;

/// Seed only at destination birth while the actual exclusive writer is held.
/// A new artifact cache beside an existing destination confers no authority.
pub(in crate::storage::maintenance::lifecycle::ownership) fn initialize(
    birth: ReferenceBirth<'_>,
) -> Result<bool, NativeError> {
    authority::verify(&birth)?;
    let domain = birth.domain;
    let Some(root_use) = ArtifactUseLease::try_exclusive(&domain.artifact_root)? else {
        return Ok(false);
    };
    if fs::symlink_metadata(domain.artifact_root.join(REFERENCE_EPOCH_FILE)).is_ok() {
        return Ok(false);
    }
    let Some(incarnation) = root_use.lock.coordination_incarnation()? else {
        return Ok(false);
    };
    if !controls::initialize(&birth, &root_use, incarnation)? {
        return Ok(false);
    }
    publish::create(domain, &root_use, incarnation)?;
    Ok(true)
}
