use super::WORKSPACE_RETIRE_BYTES;
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::collection::candidate::terminal::output::resume::Recovery;
use crate::storage::maintenance::collection::candidate::{admission, CandidateError};

impl Recovery<'_> {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output::resume::apply) fn restore_payload_stamp(
        &mut self,
        frame: &[u8; WORKSPACE_RETIRE_BYTES],
    ) -> Result<bool, CandidateError> {
        if !self.held_payload && frame[72..152].iter().any(|byte| *byte != 0) {
            let stamp = FixedFileStamp::decode_checkpoint(frame[72..152].try_into().unwrap())
                .map_err(admission)?;
            if stamp.identity() != self.retirement.origin.binding.output {
                return Ok(false);
            }
            self.retirement.payload.stamp = Some(stamp);
        }
        Ok(true)
    }
}
