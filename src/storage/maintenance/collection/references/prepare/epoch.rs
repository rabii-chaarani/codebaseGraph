use super::{CleanupMemory, ReferenceDomain, ReferenceEpoch, ReferenceIssue};
use {
    crate::storage::maintenance::collection::references::scan::control,
    crate::storage::maintenance::lifecycle::ownership::expected_reference_current,
};

pub(super) fn verify(
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<(), ReferenceIssue> {
    if !expected_reference_current(domain, expected, memory).map_err(control)? {
        return Err(ReferenceIssue::Stale);
    }
    Ok(())
}

pub(super) fn check_cancelled(cancel: &dyn Fn() -> bool) -> Result<(), ReferenceIssue> {
    if cancel() {
        return Err(ReferenceIssue::Cancelled);
    }
    Ok(())
}
