use super::binding::BoundRoot;
use super::{NativeError, PublicationRootAuthority, RootPublicationLease};
use crate::storage::locks::{file_identity, FixedLockedFile};
use crate::storage::maintenance::lifecycle::controls::CommitFact;

pub(super) fn finish<'a, 'root>(
    capability: &'a mut (dyn PublicationRootAuthority + 'root),
    bound: BoundRoot,
    selector: FixedLockedFile,
    commit: CommitFact,
) -> Result<Option<RootPublicationLease<'a, 'root>>, NativeError> {
    let binding_identity = file_identity(&bound.image.file)?;
    let lease = RootPublicationLease {
        selector,
        directory: bound.directory,
        capability,
        binding: bound.image.record,
        binding_identity,
        commit,
        usable: true,
    };
    if !lease.revalidate_existing()? {
        return Ok(None);
    }
    Ok(Some(lease))
}
