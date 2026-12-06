use super::super::outcome::publisher::Publisher;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::outcome::WorkspaceRemovalProgress;
use super::super::prepared::PreparedWorkspaceRemoval;
use super::admission::Admission;

pub(super) fn run(
    prepared: &mut PreparedWorkspaceRemoval,
    admission: &mut Admission,
    grant: &mut MutationGrant,
    effect_entries: usize,
    done_entries: usize,
    done: &mut Publisher<'_>,
) -> Result<WorkspaceRemovalProgress, FixedControlError> {
    let attempt = assemble::view(prepared, admission, effect_entries, done_entries);
    execute::run(attempt, grant, done)
}

mod assemble;
mod attempt;
mod execute;
