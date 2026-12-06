use super::StateImage;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::SELECTOR,
};
use {
    crate::storage::maintenance::lifecycle::controls::encode_commit,
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
};

pub(super) fn initial(
    image: &mut StateImage,
    nonce: &[u8; 32],
    slot_digest: [u8; 32],
) -> Result<(), FixedControlError> {
    encode_commit(
        &mut image[SELECTOR as usize..SELECTOR as usize + COMMIT_BYTES],
        nonce,
        CommitFact {
            generation: 1,
            active: 0,
            slot_digest,
        },
    )
    .map_err(|_| invalid(Problem::InvalidRecord))
}
