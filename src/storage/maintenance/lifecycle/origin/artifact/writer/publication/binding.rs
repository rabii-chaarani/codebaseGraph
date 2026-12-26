use super::super::super::{
    files::named::{payload_identity, receipt_identity},
    lease_scope::scope,
    OriginFacts,
};
use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::controls::RootPublicationLease;

pub(super) fn verify(
    facts: &OriginFacts,
    lease: &RootPublicationLease<'_, '_>,
    directory: &RootedDirectory,
) -> Result<(), NativeError> {
    if !lease.revalidate_existing()?
        || scope(lease) != facts.scope
        || directory.identity() != facts.directory
        || payload_identity(directory)? != facts.payload
        || receipt_identity(directory)? != facts.receipt
    {
        return Err(NativeError::InvalidInput(
            "artifact_origin_publication_changed".into(),
        ));
    }
    Ok(())
}
