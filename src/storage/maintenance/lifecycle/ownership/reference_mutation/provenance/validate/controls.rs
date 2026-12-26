use crate::error::NativeError;
use crate::storage::locks::LockMode;

use super::super::super::super::{directory_identity, REFERENCE_ACTIVITY_FILE};
use super::ArtifactRootProducerCapability;

pub(super) fn current(owner: &ArtifactRootProducerCapability<'_>) -> Result<bool, NativeError> {
    let binding = &owner.binding;
    Ok(directory_identity(owner.root)? == binding.root
        && owner
            .root_use
            .verifies(&owner.root.join(".use.lock"), owner.root_use.mode())?
        && owner.root_use.identity()? == binding.coordination
        && owner.root_use.coordination_incarnation()? == Some(binding.incarnation)
        && owner
            .activity
            .verifies(&owner.root.join(REFERENCE_ACTIVITY_FILE), LockMode::Shared)?)
}
