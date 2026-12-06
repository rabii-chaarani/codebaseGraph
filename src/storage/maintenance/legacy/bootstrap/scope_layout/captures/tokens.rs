use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::invalid;

pub(super) fn generate() -> Result<[[u8; 32]; 3], FixedControlError> {
    let mut tokens = [[0; 32]; 3];
    for token in &mut tokens {
        getrandom::fill(token).map_err(|_| invalid(Problem::InvalidRecord))?;
    }
    Ok(tokens)
}
