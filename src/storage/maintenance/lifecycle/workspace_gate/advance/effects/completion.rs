use super::super::super::outcome::publisher::Publisher;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::outcome::{RemovedWorkspace, WorkspaceRemovalProgress};
use super::super::super::record::spec::RemovalSpec;
use super::Effects;

mod token;

pub(super) fn publish(
    effects: &mut Effects<'_>,
    spec: &RemovalSpec,
    removed: Option<&RemovedWorkspace>,
    left: usize,
    grant: &mut MutationGrant,
    done: &mut Publisher<'_>,
) -> Result<WorkspaceRemovalProgress, FixedControlError> {
    let reset_start = effects.transport.recovery_end;
    let reset_end = effects.transport.writes.count;
    let reset = (reset_end - reset_start) * 2;
    if left < effects.done_entries + reset {
        // Keep the exact Removing intent for a later recovered-missing observation.
        return Ok(WorkspaceRemovalProgress::Pending);
    }
    grant.check_time()?;
    token::emit(spec, removed, grant, done)?;
    effects
        .controls
        .replay(effects.transport, reset_start..reset_end, grant)?;
    Ok(WorkspaceRemovalProgress::Complete)
}
