use crate::storage::maintenance::lifecycle::admission::{
    ownership, AdmissionError, CanonicalMutation, EpochAdvance, EpochLock, MutationGrant,
    PreparedCanonical,
};

use super::handles::Held;

mod parts;

pub(super) fn run(
    prepared: &mut PreparedCanonical,
    held: &Held,
    grant: &mut MutationGrant,
    effect_entries: usize,
    apply: &mut impl FnMut(&CanonicalMutation<'_>, &mut MutationGrant) -> Result<(), AdmissionError>,
) -> Result<EpochAdvance, AdmissionError> {
    let parts::Borrowed {
        epoch,
        read,
        scratch,
        origin,
        mut verify,
    } = parts::borrow(prepared);
    ownership::with_canonical_epoch_handles(
        &epoch.frame(),
        EpochLock::Fixed(held.root_writer()),
        EpochLock::Fixed(held.root_use()),
        read,
        scratch,
        grant,
        effect_entries,
        &mut |scratch, grant| verify.recheck(scratch, grant),
        &mut |advance, grant| apply(&held.authority(origin, advance), grant),
    )
}
