use super::super::super::{CleanupMemory, MaintenanceTarget, ReferenceDomain};
use super::{CandidateError, CandidateReport, Probe, Work, WorkCategory};
use crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch;

#[inline(never)]
pub(in crate::storage::maintenance::collection::candidate) fn prepare_artifact_candidate(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    category: Option<WorkCategory>,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    report: &mut CandidateReport,
) -> Result<Option<Work>, CandidateError> {
    let probe = Probe {
        target,
        domain,
        expected,
        memory,
        cancel,
    };
    probe.prepare_slot(category, report)
}
