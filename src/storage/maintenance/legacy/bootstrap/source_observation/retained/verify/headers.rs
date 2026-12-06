use super::super::Headers;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::bootstrap::raw_coordination;
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;

pub(super) fn verify(
    headers: &Headers,
    gate: &File,
    owner: &File,
) -> Result<(), FixedControlError> {
    if raw_coordination(gate)? != headers.gate || raw_coordination(owner)? != headers.owner {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
