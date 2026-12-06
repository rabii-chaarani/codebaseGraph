mod identities;

use super::super::PreparedPromotion;
use crate::storage::locks::{
    created_file_nonce, FixedControlError, FixedControlProblem as Problem, RootedDirectory,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;

pub(super) fn require(
    promotion: &PreparedPromotion,
    root: &RootedDirectory,
    state: &File,
    gate: &File,
    owner: &File,
    job: &[u8; 32],
) -> Result<(), FixedControlError> {
    promotion.state_stamp.recheck(state)?;
    promotion.state_stamp.recheck(&promotion.state_pin)?;
    identities::verify(&promotion.binding, root, state, gate, owner)?;
    if created_file_nonce(state)? != Some(*job) {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
