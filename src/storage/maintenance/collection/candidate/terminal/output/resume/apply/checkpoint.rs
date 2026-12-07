mod stamp;

use super::WORKSPACE_RETIRE_BYTES;
use crate::storage::maintenance::collection::candidate::terminal::output::resume::Recovery;

impl Recovery<'_> {
    pub(super) fn accept_payload_facts(&mut self, frame: &[u8; WORKSPACE_RETIRE_BYTES]) -> bool {
        if self.held_payload && !self.matches_payload_facts(frame) {
            return false;
        }
        self.retirement.payload.length = u64::from_le_bytes(frame[152..160].try_into().unwrap());
        self.retirement.payload.digest = frame[160..192].try_into().unwrap();
        true
    }

    pub(in crate::storage::maintenance::collection::candidate::terminal::output::resume::apply) fn matches_payload_facts(
        &self,
        frame: &[u8; WORKSPACE_RETIRE_BYTES],
    ) -> bool {
        frame[152..160] == self.retirement.payload.length.to_le_bytes()
            && frame[160..192] == self.retirement.payload.digest
    }
}
