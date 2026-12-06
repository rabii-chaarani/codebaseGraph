use crate::error::NativeError;
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::generation_gate::gate::bootstrap::files::FreshGateFiles;
use crate::storage::maintenance::lifecycle::generation_gate::gate::names::images::START_SELECTOR;
use {
    crate::storage::maintenance::lifecycle::controls::encode_commit,
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
};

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
