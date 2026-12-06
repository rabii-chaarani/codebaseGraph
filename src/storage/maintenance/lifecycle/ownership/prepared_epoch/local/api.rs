use crate::storage::locks::{FixedControlError as Error, FixedControlScratch, FixedLockedFile};
use {
    crate::storage::maintenance::collection::budget::MutationGrant,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::super::super::CanonicalEpochAdvance;
use super::super::PreparedEpoch;
use super::{transition, LocalIo};

impl PreparedEpoch {
    /// Invalidate CURRENT global E under Shared activity + Exclusive serial.
    /// Immutable local source E/A/G are deliberately not parameters to this
    /// primitive. It cannot relabel a local sealed source as global references.
    #[cfg(test)]
    pub(in crate::storage) fn with_local_invalidation(
        &self,
        read: &mut ReservedBytes,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
        effect_entries: usize,
        apply: &mut impl FnMut(CanonicalEpochAdvance, &mut MutationGrant) -> Result<(), Error>,
    ) -> Result<CanonicalEpochAdvance, Error> {
        self.with_local_validated(
            read,
            scratch,
            grant,
            effect_entries,
            &mut |_, _| Ok(()),
            apply,
        )
    }
    pub(in crate::storage) fn with_local_validated(
        &self,
        read: &mut ReservedBytes,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
        effect_entries: usize,
        validate: &mut impl FnMut(&mut FixedControlScratch, &mut MutationGrant) -> Result<(), Error>,
        apply: &mut impl FnMut(CanonicalEpochAdvance, &mut MutationGrant) -> Result<(), Error>,
    ) -> Result<CanonicalEpochAdvance, Error> {
        self.with_local_validated_owned_root(
            None,
            read,
            scratch,
            grant,
            effect_entries,
            validate,
            apply,
        )
    }
    // Keep independent borrowed authorities and caller-owned scratch explicit.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::storage) fn with_local_validated_owned_root(
        &self,
        borrowed_root: Option<&FixedLockedFile>,
        read: &mut ReservedBytes,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
        effect_entries: usize,
        validate: &mut impl FnMut(&mut FixedControlScratch, &mut MutationGrant) -> Result<(), Error>,
        apply: &mut impl FnMut(CanonicalEpochAdvance, &mut MutationGrant) -> Result<(), Error>,
    ) -> Result<CanonicalEpochAdvance, Error> {
        let io = LocalIo {
            read,
            scratch,
            grant,
        };
        transition::advance(
            self.frame(),
            borrowed_root,
            io,
            effect_entries,
            validate,
            apply,
        )
    }
}
