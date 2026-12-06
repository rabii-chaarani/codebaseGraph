use crate::storage::locks::{FixedControlError as Error, FixedControlScratch};
use {
    crate::storage::maintenance::collection::budget::MutationGrant,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::{CanonicalEpochAdvance, CanonicalEpochFrame, EpochLock};

mod execute;

use execute::EpochIo;

// Keep the two borrowed authorities and the caller's reserved scratch explicit.
#[allow(clippy::too_many_arguments)]
pub(in crate::storage) fn with_canonical_epoch_handles(
    frame: &CanonicalEpochFrame<'_>,
    writer: EpochLock<'_>,
    root_use: EpochLock<'_>,
    read: &mut ReservedBytes,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
    effect_entries: usize,
    validate: &mut impl FnMut(&mut FixedControlScratch, &mut MutationGrant) -> Result<(), Error>,
    apply: &mut impl FnMut(CanonicalEpochAdvance, &mut MutationGrant) -> Result<(), Error>,
) -> Result<CanonicalEpochAdvance, Error> {
    let io = EpochIo {
        read,
        scratch,
        grant,
    };
    execute::transition(frame, writer, root_use, io, effect_entries, validate, apply)
}
