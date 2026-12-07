use crate::storage::locks::{FixedControlError, FixedControlProblem};

use super::Control;

pub(in crate::storage::maintenance::collection::generation_engine) fn operation_id(
) -> Result<[u8; 32], FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::Changed);
    let mut operation = [0; 32];
    getrandom::fill(&mut operation).map_err(|_| invalid())?;
    if operation == [0; 32] {
        return Err(invalid());
    }
    Ok(operation)
}

impl Control {
    pub(in crate::storage::maintenance::collection::generation_engine) fn tombstone(
        &self,
    ) -> [u8; 73] {
        let mut b = [0; 73];
        b[..9].copy_from_slice(b".retired-");
        let mut operation = self.operation;
        operation[31] ^= self.selected;
        for (i, value) in operation.iter().enumerate() {
            b[9 + i * 2] = b"0123456789abcdef"[usize::from(value >> 4)];
            b[10 + i * 2] = b"0123456789abcdef"[usize::from(value & 15)];
        }
        b
    }
}
