use super::{FixedControlError, StateImage};
use crate::storage::locks::{read_fixed_range, FixedControlProblem as Problem};
use crate::storage::maintenance_legacy_guard::{invalid, STATE_BYTES};
use std::fs::File;

pub(super) fn verify(state: &File, expected: &StateImage) -> Result<(), FixedControlError> {
    let mut raw = [0; STATE_BYTES as usize];
    read_fixed_range(state, 0, &mut raw)?;
    let mut unwritten = false;
    for (actual, expected) in raw.iter().copied().zip(expected.iter().copied()) {
        if actual != expected {
            if actual != 0 {
                return Err(invalid(Problem::Changed));
            }
            unwritten = true;
        } else if unwritten && actual != 0 {
            return Err(invalid(Problem::Changed));
        }
    }
    Ok(())
}
