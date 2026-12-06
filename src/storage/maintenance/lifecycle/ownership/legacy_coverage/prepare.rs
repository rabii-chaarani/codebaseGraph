use crate::storage::locks::FixedControlProblem as Problem;
mod assemble;
mod plan;
mod snapshot;

use super::{controls::verify_acknowledged, PreparedLegacyCoverage};
use crate::storage::locks::FixedControlError as Error;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

/// Prepare the next step after genuine administrative enrollment.
pub(crate) fn prepare_legacy_coverage(
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyCoverage>, Error> {
    let floor = memory
        .reserve(
            std::mem::size_of::<PreparedLegacyCoverage>()
                + 65536
                + domain.artifact_root.as_os_str().as_encoded_bytes().len() * 24,
        )
        .map_err(Error::Resource)?;
    let roots = snapshot::roots::Roots::open(domain)?;
    let use_file = roots.artifact.open_readonly_file(b".use.lock")?;
    let mut read = [0; 4096];
    let observed = snapshot::observe(domain, &roots, &use_file, &mut read)?;
    verify_acknowledged(
        &observed.ledger.ids[..observed.ledger.index],
        observed.ledger.operation,
        &roots.managed,
        &roots.artifact,
        || Ok(()),
    )?;
    assemble::prepare(domain, &roots, observed, floor, &mut read, memory)
}
