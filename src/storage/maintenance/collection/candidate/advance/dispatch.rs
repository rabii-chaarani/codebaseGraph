mod effects;
#[cfg(test)]
mod trace;

use super::super::Work;
use crate::storage::{
    locks::FixedControlError,
    maintenance::collection::{
        budget::MutationGrant,
        candidate::{CandidateError, CandidateReport},
        scheduler::LegacyQuiescenceConfirmation,
    },
};

pub(super) fn apply(
    selected: &mut Work,
    grant: &mut MutationGrant,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    report: &mut CandidateReport,
    needs_disposal: &mut bool,
) -> Result<Result<(), FixedControlError>, CandidateError> {
    #[cfg(test)]
    let operation = trace::operation(selected);
    let result = effects::apply(selected, grant, confirmation, report, needs_disposal)?;
    #[cfg(test)]
    trace::report(operation, &result);
    Ok(result)
}
