mod epoch;
mod reservation;

use super::{scan, ArtifactReferences, ReferenceIssue};
use {
    crate::storage::inventory::MaintenanceTarget, crate::storage::locks::FixedControlScratch,
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

/// Observe every relevant current manifest under the ORIGINAL expected epoch.
/// All generations are retained as references (including leased and recoverable
/// predecessors). Runs or Direct publication evidence defer absence until their
/// real owner reconciles them. Before/after exclusive activity observations
/// reject a producer already live at capture as well as a producer starting
/// during this scan; no lock survives either observation.
pub(crate) fn prepare_artifact_references(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    key: [u8; 32],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<ArtifactReferences, ReferenceIssue> {
    super::prepare_artifact_references_with_context(
        target,
        domain,
        expected,
        key,
        memory,
        cancel,
        &mut |_, _| Ok(()),
    )
}
/// The visitor borrows a dedicated, bound source FD only while its complete
/// context is observed. No context is usable unless the returned complete flag
/// and ORIGINAL-E final seal both succeed. No FD/catalog union is retained.
pub(crate) fn prepare_artifact_references_with_context(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    key: [u8; 32],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    visit: &mut scan::ManifestVisitor<'_>,
) -> Result<ArtifactReferences, ReferenceIssue> {
    epoch::check_cancelled(cancel)?;
    let _floor = reservation::reserve(target, domain, memory)?;
    let mut scratch =
        FixedControlScratch::new(memory.reserve(FixedControlScratch::required_bytes())?)
            .map_err(scan::control)?;
    epoch::verify(domain, expected, memory)?;
    let observed = scan::Inputs {
        key,
        memory,
        cancel,
        visit,
    }
    .observe(target, domain, &mut scratch)?;
    epoch::check_cancelled(cancel)?;
    epoch::verify(domain, expected, memory)?;
    Ok(observed)
}
