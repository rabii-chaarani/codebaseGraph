use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};

use super::ReferenceMutation;
use entry::WorkspaceBirth;

mod controls;
pub(super) mod entry;
mod owner;
mod parent;
mod registry;

pub(in crate::storage) struct FreshWorkspacePublisher {
    pub(in crate::storage) anchor: RootedDirectory,
    pub(in crate::storage) nonce: [u8; 32],
    pub(in crate::storage) owner: FileIdentity,
    pub(in crate::storage) parent_root: FileIdentity,
    pub(in crate::storage) parent_coordination: FileIdentity,
    pub(in crate::storage) parent_nonce: [u8; 32],
    pub(in crate::storage) parent_cohort: FileIdentity,
    pub(in crate::storage) publication_binding: FileIdentity,
    pub(in crate::storage) registry: FileIdentity,
}

fn initialize(
    birth: WorkspaceBirth<'_>,
    mutation: &ReferenceMutation<'_>,
) -> Result<Option<FreshWorkspacePublisher>, NativeError> {
    let Some(parent) = parent::current(mutation, birth.domain)? else {
        return Ok(None);
    };
    let Some(registry_id) = registry::verify(&birth)? else {
        return Ok(None);
    };
    let (anchor, nonce) = owner::initialize(&birth)?;
    let Some(publication_binding) = controls::publish(&anchor, birth.owner, nonce)? else {
        return Ok(None);
    };
    Ok(Some(FreshWorkspacePublisher {
        anchor,
        nonce,
        owner: birth.owner.identity()?,
        parent_root: parent.root_identity(),
        parent_coordination: parent.coordination_identity(),
        parent_nonce: parent.incarnation(),
        parent_cohort: parent.cohort_identity(),
        publication_binding,
        registry: registry_id,
    }))
}
