mod invoke;
mod prepare;

pub(crate) use invoke::{
    with_scoped_reference_invalidation, with_scoped_reference_invalidation_owned_root,
};
pub(crate) use prepare::prepare_scoped_invalidation;

use super::{FixedControlScratch, PreparedEpoch, ReservedBytes};

/// Global invalidation component for independently proven scoped roles. It
/// grants NO generation/workspace/payload ownership itself. The role module
/// retains its actual fixed local leases and immutable retirement/source proof.
pub(crate) struct PreparedScopedInvalidation {
    epoch: PreparedEpoch,
    read: ReservedBytes,
    scratch: FixedControlScratch,
}
impl PreparedScopedInvalidation {
    pub(crate) fn root_facts(
        &self,
    ) -> (
        crate::storage::locks::FileIdentity,
        crate::storage::locks::FileIdentity,
        [u8; 32],
        crate::storage::locks::FileIdentity,
    ) {
        self.epoch.root_facts()
    }
}
