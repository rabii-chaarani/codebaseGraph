use super::super::{deferred, CandidateAdvance, CandidateHotFrame};
use super::{classify, dispatch, schedule};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::CandidateError;
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;

pub(crate) fn advance_candidate(
    hot: CandidateHotFrame<'_>,
    grant: &mut MutationGrant,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
) -> Result<CandidateAdvance, CandidateError> {
    let prepared = hot.prepared;
    let mut report = prepared.report;
    if grant.check_time().is_err() {
        deferred(&mut report, 2);
        return Ok(classify::deferred(report));
    }
    let mut work = prepared
        .work
        .try_borrow_mut()
        .map_err(|_| CandidateError::InvalidEvidence)?;
    let Some(selected) = schedule::publish(&mut work, grant, &mut report)? else {
        return Ok(classify::deferred(report));
    };
    let mut needs_disposal = false;
    let result = dispatch::apply(
        selected,
        grant,
        confirmation,
        &mut report,
        &mut needs_disposal,
    )?;
    classify::finish(result, report, needs_disposal)
}
