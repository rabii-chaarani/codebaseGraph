use super::super::super::super::locks::{FixedControlError, FixedControlProblem};
use super::super::super::super::maintenance_budget::MutationGrant;
use super::super::super::super::maintenance_controls::{encode_commit, CommitFact, COMMIT_BYTES};
use super::super::super::disk::SELECTOR;
use super::super::durable::write_range;
use std::fs::File;

pub(in crate::storage::maintenance_legacy_guard) fn commit_image(
    nonce: &[u8; 32],
    commit: CommitFact,
) -> Result<[u8; COMMIT_BYTES], FixedControlError> {
    let mut bytes = [0; COMMIT_BYTES];
    encode_commit(&mut bytes, nonce, commit)
        .map_err(|_| FixedControlError::Invalid(FixedControlProblem::InvalidRecord))?;
    Ok(bytes)
}

pub(in crate::storage::maintenance_legacy_guard) fn write_commit(
    state: &File,
    nonce: &[u8; 32],
    commit: CommitFact,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    write_range(state, SELECTOR, &commit_image(nonce, commit)?, grant)
}
