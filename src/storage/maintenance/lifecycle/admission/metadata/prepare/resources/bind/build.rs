use super::super::{FixedControlScratch, MemoryBox, PreparedEpoch, ReferenceDomain, ReservedBytes};
use super::{AdmissionError, CleanupMemory};

// Isolate fallible by-value constructors from the retained metadata frame.
#[inline(never)]
pub(super) fn private_metadata_scratch(
    memory: &CleanupMemory,
) -> Result<MemoryBox<FixedControlScratch>, AdmissionError> {
    let scratch = FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(AdmissionError::Resource)?,
    )?;
    MemoryBox::new(scratch, memory).map_err(AdmissionError::Resource)
}
#[inline(never)]
pub(super) fn private_metadata_epoch(
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
    read: &mut ReservedBytes,
    scratch: &mut FixedControlScratch,
) -> Result<MemoryBox<PreparedEpoch>, AdmissionError> {
    let epoch = PreparedEpoch::prepare_local(domain, memory, read, scratch)?;
    MemoryBox::new(epoch, memory).map_err(AdmissionError::Resource)
}

pub(super) fn read_buffer(memory: &CleanupMemory) -> Result<ReservedBytes, AdmissionError> {
    memory
        .reserve(4096)
        .map_err(AdmissionError::Resource)?
        .bytes(4096)
        .map_err(AdmissionError::Resource)
}
