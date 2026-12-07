use super::{image, invalid, AdmissionError, PreparedPrivateMetadata, Problem};
use crate::storage::maintenance::lifecycle::controls as c;

pub(super) fn recover(
    bytes: &mut [u8],
    prepared: &PreparedPrivateMetadata,
    intent: c::IntentFact,
) -> Result<c::CommitFact, AdmissionError> {
    let source = &prepared.images.as_slice()[2 * c::SLOT_BYTES + c::COMMIT_BYTES..];
    let (slot, intent_bytes, commit) = image::fields(bytes);
    slot.copy_from_slice(&source[96..96 + c::SLOT_BYTES]);
    intent_bytes.copy_from_slice(source);
    let next = c::CommitFact {
        generation: intent.after,
        active: intent.target,
        slot_digest: intent.slot_digest,
    };
    c::encode_commit(commit, &prepared.origin.incarnation, next)
        .map_err(|_| invalid(Problem::InvalidRecord))?;
    Ok(next)
}
