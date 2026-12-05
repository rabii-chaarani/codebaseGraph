use super::super::super::super::locks::{FixedControlError, FixedControlProblem};
use super::super::super::super::maintenance_controls::CommitFact;
use super::super::super::{
    record::image::RECORD_BYTES,
    record::{read::decode_payload, Record},
    slots::{Facts, Images},
};

pub(super) fn read(
    images: &Images,
    facts: &Facts,
    commit: CommitFact,
) -> Result<Record, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let slot = facts.slots[commit.active].ok_or_else(invalid)?;
    if slot.payload_len != RECORD_BYTES {
        return Err(invalid());
    }
    decode_payload(images.slot_bytes(commit.active), commit.generation)
}
