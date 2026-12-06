use crate::error::NativeError;
use {
    crate::storage::maintenance::lifecycle::controls::encode_commit,
    crate::storage::maintenance::lifecycle::controls::encode_intent,
    crate::storage::maintenance::lifecycle::controls::encode_slot,
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::INTENT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

use {
    crate::storage::maintenance::lifecycle::generation_gate::scratch::GateState,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch,
};

impl RemovalScratch {
    pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch) fn transition(
        &mut self,
        current: CommitFact,
        state: GateState,
    ) -> Result<CommitFact, NativeError> {
        let generation = current
            .generation
            .checked_add(1)
            .ok_or_else(|| NativeError::InvalidInput("generation_gate_sequence_overflow".into()))?;
        let mut slot = [0; SLOT_BYTES];
        let fact = encode_slot(&mut slot, &self.binding.nonce, generation, &state.encode())
            .map_err(|_| NativeError::InvalidInput("generation_gate_codec".into()))?;
        let mut intent = [0; INTENT_BYTES];
        let target = encode_intent(&mut intent, &self.binding.nonce, current, &slot)
            .map_err(|_| NativeError::InvalidInput("generation_gate_codec".into()))?
            .target;
        let next = CommitFact {
            generation,
            active: target,
            slot_digest: fact.digest,
        };
        let mut commit = [0; COMMIT_BYTES];
        encode_commit(&mut commit, &self.binding.nonce, next)
            .map_err(|_| NativeError::InvalidInput("generation_gate_codec".into()))?;
        self.push(0, COMMIT_BYTES as u64, &intent)?;
        self.push(1 + target as u8, 0, &slot)?;
        self.push(0, 0, &commit)?;
        Ok(next)
    }
}
