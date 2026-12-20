use super::{
    EpochAdvance, FixedControlError, MutationGrant, PreparedTerminalWorkspace,
    TerminalWorkspaceLease,
};
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::admission::with_scoped_reference_invalidation;

pub(super) fn run(
    prepared: &mut PreparedTerminalWorkspace,
    directory: &RootedDirectory,
    grant: &mut MutationGrant,
    entries: usize,
    apply: &mut impl FnMut(
        &TerminalWorkspaceLease<'_>,
        &mut MutationGrant,
    ) -> Result<(), FixedControlError>,
) -> Result<EpochAdvance, FixedControlError> {
    let frame = &prepared.frame;
    let barrier = prepared.barrier.as_ref();
    with_scoped_reference_invalidation(
        &mut prepared.epoch,
        None,
        grant,
        entries,
        &mut |scratch, grant| {
            frame.check(scratch, grant)?;
            if let Some(barrier) = barrier {
                barrier.check(scratch, grant)?;
            }
            Ok(())
        },
        &mut |_, grant| apply(&TerminalWorkspaceLease { directory, frame }, grant),
    )
}
