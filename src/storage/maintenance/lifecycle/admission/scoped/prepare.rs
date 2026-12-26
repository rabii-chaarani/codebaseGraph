use super::super::{AdmissionError, CleanupMemory, ReferenceDomain};
use super::{FixedControlScratch, PreparedEpoch, PreparedScopedInvalidation};

pub(crate) fn prepare_scoped_invalidation(
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<PreparedScopedInvalidation, AdmissionError> {
    let mut scratch = FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(AdmissionError::Resource)?,
    )?;
    let mut read = memory
        .reserve(2048)
        .map_err(AdmissionError::Resource)?
        .bytes(2048)
        .map_err(AdmissionError::Resource)?;
    let epoch = PreparedEpoch::prepare_local(domain, memory, &mut read, &mut scratch)?;
    Ok(PreparedScopedInvalidation {
        epoch,
        read,
        scratch,
    })
}
