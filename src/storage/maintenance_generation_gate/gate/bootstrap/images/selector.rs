use crate::error::NativeError;
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance_controls::{
    encode_commit, CommitFact, COMMIT_BYTES, SELECTOR_BYTES,
};
use crate::storage::maintenance_generation_gate::gate::bootstrap::files::FreshGateFiles;
use crate::storage::maintenance_generation_gate::gate::names::images::START_SELECTOR;

pub(super) fn create(
    created: &mut FreshGateFiles<'_>,
    nonce: &[u8; 32],
    slot_digest: [u8; 32],
) -> Result<FileIdentity, NativeError> {
    let mut selector = [0; SELECTOR_BYTES];
    encode_commit(
        &mut selector[..COMMIT_BYTES],
        nonce,
        CommitFact {
            generation: 0,
            active: 0,
            slot_digest,
        },
    )
    .map_err(|_| NativeError::InvalidInput("generation_gate_codec".into()))?;
    created.create(START_SELECTOR, &selector)
}
