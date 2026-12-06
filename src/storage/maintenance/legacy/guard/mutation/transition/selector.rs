use super::super::super::disk::SELECTOR;
use super::super::durable::write_range;
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;
use {crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem};
use {
    crate::storage::maintenance::lifecycle::controls::encode_commit,
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
};

pub(in crate::storage::maintenance::legacy::guard) fn commit_image(
    nonce: &[u8; 32],
    commit: CommitFact,
) -> Result<[u8; COMMIT_BYTES], FixedControlError> {
    let mut bytes = [0; COMMIT_BYTES];
    encode_commit(&mut bytes, nonce, commit)
        .map_err(|_| FixedControlError::Invalid(FixedControlProblem::InvalidRecord))?;
    Ok(bytes)
}

pub(in crate::storage::maintenance::legacy::guard) fn write_commit(
    state: &File,
    nonce: &[u8; 32],
    commit: CommitFact,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    write_range(state, SELECTOR, &commit_image(nonce, commit)?, grant)
}
