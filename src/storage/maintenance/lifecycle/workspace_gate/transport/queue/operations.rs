use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::ReservedBytes;
use {
    crate::storage::maintenance::lifecycle::controls::encode_commit,
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
};

use super::super::super::errors::fixed_invalid;
use super::super::step::WriteStep;
use super::WriteQueue;

impl WriteQueue {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate::transport) fn new(
        bytes: ReservedBytes,
    ) -> Self {
        Self {
            steps: std::array::from_fn(|_| None),
            count: 0,
            bytes,
        }
    }

    pub(in crate::storage::maintenance::lifecycle::workspace_gate::transport) fn push(
        &mut self,
        file: usize,
        offset: u64,
        image: &[u8],
    ) -> Result<(), FixedControlError> {
        if self.count == 8 || image.len() > SELECTOR_BYTES {
            return Err(fixed_invalid());
        }
        let start = self.count * SELECTOR_BYTES;
        self.bytes.as_mut_slice()[start..start + image.len()].copy_from_slice(image);
        self.steps[self.count] = Some(WriteStep {
            file,
            offset,
            start,
            len: image.len(),
        });
        self.count += 1;
        Ok(())
    }
    pub(in crate::storage::maintenance::lifecycle::workspace_gate::transport) fn push_commit(
        &mut self,
        nonce: &[u8; 32],
        commit: CommitFact,
    ) -> Result<(), FixedControlError> {
        let mut image = [0; COMMIT_BYTES];
        encode_commit(&mut image, nonce, commit).map_err(|_| fixed_invalid())?;
        self.push(0, 0, &image)
    }
}
