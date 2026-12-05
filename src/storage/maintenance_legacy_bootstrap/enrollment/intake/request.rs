use crate::storage::maintenance_legacy_bootstrap::AcceptedLegacyRootCohort;
use crate::storage::maintenance_ownership::PreparedAutomaticDirect;
use crate::storage::maintenance_scheduler::LegacyQuiescenceConfirmation;

pub(in crate::storage::maintenance_legacy_bootstrap) struct Request<'claim, 'proof, 'automatic> {
    pub(in crate::storage::maintenance_legacy_bootstrap) confirmation:
        Option<&'claim LegacyQuiescenceConfirmation<'proof>>,
    pub(in crate::storage::maintenance_legacy_bootstrap) cohort:
        Option<&'claim AcceptedLegacyRootCohort>,
    pub(in crate::storage::maintenance_legacy_bootstrap) automatic:
        Option<&'automatic mut PreparedAutomaticDirect>,
}
