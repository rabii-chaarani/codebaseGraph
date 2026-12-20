use crate::storage::maintenance::lifecycle::ownership::callbacks;
use crate::storage::{
    locks::{FixedControlError as Error, FixedControlScratch, FixedLockedFile},
    maintenance::collection::budget::{MutationGrant, ReservedBytes},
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
        apply: &mut callbacks::Apply<'_>,
    ) -> Result<CanonicalEpochAdvance, Error> {
        self.with_local_validated(
            None,
            read,
            scratch,
            grant,
            callbacks::Effects {
                entries: effect_entries,
                validate: &mut |_, _| Ok(()),
                apply,
            },
        )
    }
    pub(in crate::storage) fn with_local_validated(
        &self,
        borrowed_root: Option<&FixedLockedFile>,
        read: &mut ReservedBytes,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
        effects: callbacks::Effects<'_>,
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
            effects.entries,
            effects.validate,
            effects.apply,
        )
    }
}
