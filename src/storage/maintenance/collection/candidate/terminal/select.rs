mod prepare;
mod scan;

use super::super::{
    CandidateError, CandidateReport, CleanupMemory, MaintenanceTarget, ReferenceDomain, Work,
};
use crate::storage::maintenance::{CursorAddress, WorkCategory};

struct Search<'a> {
    target: &'a MaintenanceTarget,
    domain: &'a ReferenceDomain,
    memory: &'a CleanupMemory,
    cancel: &'a dyn Fn() -> bool,
    category: WorkCategory,
    after: Option<CursorAddress>,
}

#[inline(never)]
pub(in crate::storage::maintenance::collection::candidate) fn prepare_terminal_candidate(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    report: &mut CandidateReport,
    category: WorkCategory,
    after: Option<CursorAddress>,
) -> Result<Option<Work>, CandidateError> {
    let search = Search {
        target,
        domain,
        memory,
        cancel,
        category,
        after,
    };
    if let Some(work) = prepare::pending(&search)? {
        return Ok(Some(work));
    }
    search.registries(report)
}
