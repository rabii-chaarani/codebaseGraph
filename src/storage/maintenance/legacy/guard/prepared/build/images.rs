mod intent;

use super::super::super::{
    mutation::transition::commit_image,
    record::{read::decode_payload, Record},
};
use crate::storage::locks::FixedControlError;
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

pub(super) struct EncodedRecovery {
    pub(super) after: Record,
    pub(super) commit: CommitFact,
    pub(super) slot: [u8; SLOT_BYTES],
    pub(super) commit_image: [u8; COMMIT_BYTES],
}

pub(super) fn read(state: &File, nonce: &[u8; 32]) -> Result<EncodedRecovery, FixedControlError> {
    let (intent, slot) = intent::read(state, nonce)?;
    let after = decode_payload(&slot, intent.after)?;
    let commit = CommitFact {
        generation: intent.after,
        active: intent.target,
        slot_digest: intent.slot_digest,
    };
    let commit_image = commit_image(nonce, commit)?;
    Ok(EncodedRecovery {
        after,
        commit,
        slot,
        commit_image,
    })
}
