use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::lifecycle::controls::encode_intent,
    crate::storage::maintenance::lifecycle::controls::encode_slot,
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::INTENT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

use super::super::super::errors::fixed_invalid;
use super::super::super::record::RemovalState;
use super::WriteQueue;

impl WriteQueue {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate::transport) fn stage_slot(
        &mut self,
        incarnation: &[u8; 32],
        before: CommitFact,
        state: RemovalState,
        generation: u64,
    ) -> Result<CommitFact, FixedControlError> {
        let mut slot = [0; SLOT_BYTES];
        let fact = encode_slot(&mut slot, incarnation, generation, &state.encode())
            .map_err(|_| fixed_invalid())?;
        let mut intent = [0; INTENT_BYTES];
        let next =
            encode_intent(&mut intent, incarnation, before, &slot).map_err(|_| fixed_invalid())?;
        self.push(0, COMMIT_BYTES as u64, &intent)?;
        self.push(1 + next.target, 0, &slot)?;
        Ok(CommitFact {
            generation,
            active: next.target,
            slot_digest: fact.digest,
        })
    }
}
