use super::super::super::super::evidence;
use super::super::super::super::MaintenanceTarget;
use super::{CandidateError, CandidateReport, ReferenceDomain};

pub(super) fn for_target(
    target: &MaintenanceTarget,
    report: &mut CandidateReport,
) -> Result<Option<ReferenceDomain>, CandidateError> {
    let domain = if let Some(pair) = &target.direct_pair {
        ReferenceDomain::for_direct_paths(&pair.database, &pair.manifest)
    } else if let Some(storage) = &target.storage_root {
        ReferenceDomain::for_managed_root(storage)
    } else {
        report.unknown = true;
        report.reasons |= 1 << 9;
        return Ok(None);
    };
    domain.map(Some).map_err(evidence)
}
