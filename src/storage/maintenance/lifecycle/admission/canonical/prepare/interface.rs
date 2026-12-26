use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, CleanupMemory, MaintenanceTarget, PreparedCanonical, ReferenceDomain,
    ReferenceEpoch,
};

use super::{assemble, initial};

/// Capture E BEFORE complete reference/origin preparation. The caller owns that
/// complete reference result; this seal binds its same immutable E to current
/// configuration, physical namespace and constant-count lock/registry checks.
pub(crate) fn prepare_canonical(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<PreparedCanonical, AdmissionError> {
    let initial = initial::capture(target, domain, expected, memory)?;
    assemble::finish(target, initial)
}
