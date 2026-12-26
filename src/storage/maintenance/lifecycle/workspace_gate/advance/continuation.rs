use super::{
    super::{
        outcome::{publisher::Publisher, WorkspaceRemovalProgress},
        prepared::PreparedWorkspaceRemoval,
    },
    admission::Admission,
};
use crate::storage::{locks::FixedControlError, maintenance::collection::budget::MutationGrant};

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
