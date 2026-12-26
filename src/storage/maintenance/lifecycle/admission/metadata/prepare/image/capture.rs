use super::super::super::super::FixedControlScratch;
use super::super::{entries::Slots, AdmissionError, CleanupMemory, RootOriginBinding};
use super::{read, verify, Images};
use crate::storage::maintenance::lifecycle::controls::{SELECTOR_BYTES, SLOT_BYTES};

pub(in crate::storage::maintenance::lifecycle::admission::metadata::prepare) fn capture(
    slots: &Slots,
    origin: &RootOriginBinding,
    memory: &CleanupMemory,
    scratch: &mut FixedControlScratch,
) -> Result<Images, AdmissionError> {
    let total = 2 * SLOT_BYTES + SELECTOR_BYTES;
    let mut bytes = memory
        .reserve(total)
        .map_err(AdmissionError::Resource)?
        .bytes(total)
        .map_err(AdmissionError::Resource)?;
    let selector_file = read::capture(slots, bytes.as_mut_slice(), scratch)?;
    let (committed, recovery) = verify::decode(bytes.as_slice(), origin)?;
    Ok(Images {
        bytes,
        committed,
        recovery,
        _selector_file: selector_file,
    })
}
