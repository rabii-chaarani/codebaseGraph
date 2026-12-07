use super::super::super::super::{invalid, Problem};
use super::super::{AdmissionError, RootOriginBinding};
use super::{CommitFact, RecoveryStep};
use crate::storage::maintenance::lifecycle::controls as c;
use crate::storage::maintenance::lifecycle::controls::SLOT_BYTES;

pub(super) fn decode(
    images: &[u8],
    origin: &RootOriginBinding,
) -> Result<(Option<CommitFact>, RecoveryStep), AdmissionError> {
    let slots = [
        c::decode_slot(&images[..SLOT_BYTES], &origin.incarnation).ok(),
        c::decode_slot(&images[SLOT_BYTES..2 * SLOT_BYTES], &origin.incarnation).ok(),
    ];
    let selector = &images[2 * SLOT_BYTES..];
    let committed = c::decode_commit(&selector[..c::COMMIT_BYTES], &origin.incarnation).ok();
    let intent = c::decode_intent(&selector[c::COMMIT_BYTES..], &origin.incarnation).ok();
    let recovery = c::recovery_step(committed, intent, slots);
    if recovery == RecoveryStep::Unknown {
        return Err(invalid(Problem::InvalidRecord));
    }
    Ok((committed, recovery))
}
