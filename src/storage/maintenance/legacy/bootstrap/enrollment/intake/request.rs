use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use crate::storage::maintenance::legacy::bootstrap::AcceptedLegacyRootCohort;
use crate::storage::maintenance::lifecycle::ownership::PreparedAutomaticDirect;

pub(in crate::storage::maintenance::legacy::bootstrap) struct Request<'claim, 'proof, 'automatic> {
    pub(in crate::storage::maintenance::legacy::bootstrap) confirmation:
        Option<&'claim LegacyQuiescenceConfirmation<'proof>>,
    pub(in crate::storage::maintenance::legacy::bootstrap) cohort:
        Option<&'claim AcceptedLegacyRootCohort>,
    pub(in crate::storage::maintenance::legacy::bootstrap) automatic:
        Option<&'automatic mut PreparedAutomaticDirect>,
}
