use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::INTENT_BYTES;

use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

impl RemovalScratch {
    pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch) fn push(
        &mut self,
        file: u8,
        offset: u64,
        bytes: &[u8],
    ) -> Result<(), NativeError> {
        if self.count == self.steps.len() || bytes.len() > INTENT_BYTES {
            return Err(NativeError::InvalidInput(
                "generation_gate_transport_capacity".into(),
            ));
        }
        let step = &mut self.steps[self.count];
        step.file = file;
        step.offset = offset;
        step.len = bytes.len();
        step.bytes[..bytes.len()].copy_from_slice(bytes);
        self.count += 1;
        Ok(())
    }
}
