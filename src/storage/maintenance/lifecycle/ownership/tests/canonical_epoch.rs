use super::*;
use crate::storage::locks::WriterLease;
use crate::storage::maintenance::lifecycle::ownership::canonical_epoch::CanonicalEpochFrame;

/// Exact private canonical E -> E+1 step, retaining owned exclusive activity
/// and serial handles through a BORROWED callback. No full Work/closure owner
/// moves in or drops on error/panic; callers retain their writer/root guards.
/// No production caller exists until full bounded admission is reviewed.
pub(super) fn with_canonical_epoch_advance(
    frame: &CanonicalEpochFrame<'_>,
    writer: &WriterLease,
    root_use: &ArtifactUseLease,
    read: &mut crate::storage::maintenance::collection::budget::ReservedBytes,
    scratch: &mut crate::storage::locks::FixedControlScratch,
    grant: &mut crate::storage::maintenance::collection::budget::MutationGrant,
    apply: &mut impl FnMut(
        CanonicalEpochAdvance,
    ) -> Result<(), crate::storage::locks::FixedControlError>,
) -> Result<CanonicalEpochAdvance, crate::storage::locks::FixedControlError> {
    if root_use.identity != frame.expected.record.root || root_use.reference_activity.is_some() {
        return Err(crate::storage::locks::FixedControlError::Invalid(
            crate::storage::locks::FixedControlProblem::GuardMismatch,
        ));
    }
    with_canonical_epoch_handles(
        frame,
        EpochLock::Legacy(writer),
        EpochLock::Legacy(&root_use.lock),
        read,
        scratch,
        grant,
        0,
        &mut |_, _| Ok(()),
        &mut |advance, _| apply(advance),
    )
}
