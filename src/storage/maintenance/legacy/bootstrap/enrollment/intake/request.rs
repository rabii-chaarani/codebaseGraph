use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use crate::storage::maintenance::legacy::bootstrap::AcceptedLegacyRootCohort;
use crate::storage::maintenance::lifecycle::ownership::PreparedAutomaticDirect;

pub(crate) struct Request<'claim, 'proof, 'automatic> {
    pub(in crate::storage::maintenance::legacy::bootstrap) confirmation:
        Option<&'claim LegacyQuiescenceConfirmation<'proof>>,
    pub(in crate::storage::maintenance::legacy::bootstrap) cohort:
        Option<&'claim AcceptedLegacyRootCohort>,
    pub(in crate::storage::maintenance::legacy::bootstrap) automatic:
        Option<&'automatic mut PreparedAutomaticDirect>,
}

// Constructors keep the three admission paths mutually exclusive.

pub(crate) fn confirmed<'claim, 'proof>(
    confirmation: Option<&'claim LegacyQuiescenceConfirmation<'proof>>,
) -> Request<'claim, 'proof, 'static> {
    Request {
        confirmation,
        cohort: None,
        automatic: None,
    }
}
pub(crate) fn cohort(cohort: &AcceptedLegacyRootCohort) -> Request<'_, 'static, 'static> {
    Request {
        confirmation: None,
        cohort: Some(cohort),
        automatic: None,
    }
}
/// Verify the guarded-creation capability under the real writer/native/root guards.
pub(crate) fn automatic(automatic: &mut PreparedAutomaticDirect) -> Request<'static, 'static, '_> {
    Request {
        confirmation: None,
        cohort: None,
        automatic: Some(automatic),
    }
}
