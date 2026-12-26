use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::with_scoped_reference_invalidation;

use super::super::super::outcome::publisher::Publisher;
use super::super::super::outcome::WorkspaceRemovalProgress;
use super::super::checks;
use super::attempt::Attempt;

pub(super) fn run(
    mut attempt: Attempt<'_>,
    grant: &mut MutationGrant,
    done: &mut Publisher<'_>,
) -> Result<WorkspaceRemovalProgress, FixedControlError> {
    let mut progress = WorkspaceRemovalProgress::Pending;
    with_scoped_reference_invalidation(
        attempt.epoch,
        None,
        grant,
        attempt.effects.effect_entries,
        &mut |_, grant| checks::run(&attempt.subject, attempt.observed, attempt.visit, grant),
        &mut |_, grant| {
            progress = attempt.effects.run(&attempt.subject, grant, done)?;
            Ok(())
        },
    )?;
    Ok(progress)
}
