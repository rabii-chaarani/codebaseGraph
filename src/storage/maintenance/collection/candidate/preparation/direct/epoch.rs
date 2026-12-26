mod domain;

use super::super::super::{deferred, evidence};
use super::{CandidateError, CandidateReport, Request};
use crate::storage::maintenance::lifecycle::ownership::{
    self, EpochObservation, ReferenceDomain, ReferenceEpoch,
};

pub(super) fn for_candidate(
    request: &Request<'_>,
    legacy_interest: bool,
    report: &mut CandidateReport,
) -> Result<Option<(ReferenceDomain, ReferenceEpoch)>, CandidateError> {
    let Some(domain) = domain::for_target(request.target, report)? else {
        return Ok(None);
    };
    // The bound bootstrap is the sole initial consumer of a one-shot confirmation.
    if legacy_interest {
        deferred(report, 3);
        return Ok(None);
    }
    match ownership::observe_reference_epoch(&domain).map_err(evidence)? {
        EpochObservation::Verified(epoch) => Ok(Some((domain, epoch))),
        EpochObservation::Pending(_) => {
            deferred(report, if request.binding.is_legacy() { 3 } else { 2 });
            Ok(None)
        }
    }
}
