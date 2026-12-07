use super::super::super::Problem;
use super::{encode_slot, Error, SLOT_BYTES};
use {
    crate::storage::maintenance::lifecycle::controls::encode_commit,
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
};

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::images) fn selector(
    out: &mut [u8],
    nonce: &[u8; 32],
    initial: &[u8],
) -> Result<usize, Error> {
    let mut first = [0; SLOT_BYTES];
    let fact =
        encode_slot(&mut first, nonce, 0, initial).map_err(|_| Error::Invalid(Problem::Changed))?;
    out[..SELECTOR_BYTES].fill(0);
    encode_commit(
        &mut out[..COMMIT_BYTES],
        nonce,
        CommitFact {
            generation: 0,
            active: 0,
            slot_digest: fact.digest,
        },
    )
    .map_err(|_| Error::Invalid(Problem::Changed))?;
    Ok(SELECTOR_BYTES)
}
