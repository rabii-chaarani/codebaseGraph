mod selection;

use super::{FixedControlError, Record, StateImage};
use crate::storage::locks::FixedControlProblem as Problem;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::SLOT0,
    crate::storage::maintenance::legacy::guard::SLOT1,
};
use {
    crate::storage::maintenance::lifecycle::controls::encode_slot,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

pub(super) fn initial(
    image: &mut StateImage,
    nonce: &[u8; 32],
    record: &Record,
) -> Result<(), FixedControlError> {
    let mut slot = [0; SLOT_BYTES];
    let fact = encode_slot(&mut slot, nonce, 1, &record.encode())
        .map_err(|_| invalid(Problem::InvalidRecord))?;
    image[SLOT0 as usize..SLOT1 as usize].copy_from_slice(&slot);
    selection::initial(image, nonce, fact.digest)
}
