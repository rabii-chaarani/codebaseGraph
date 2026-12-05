mod committed;
mod pending;

use super::super::super::locks::{FixedControlError, FixedControlProblem};
use super::super::super::maintenance_controls::{recovery_step, CommitFact, RecoveryStep};
use super::super::{record::Record, slots::Images};
use std::fs::File;

pub(super) fn read_current(
    state: &File,
    nonce: &[u8; 32],
    allow_pending: bool,
) -> Result<(Record, CommitFact, bool), FixedControlError> {
    let mut images = Images::empty();
    images.read(state)?;
    let facts = images.decode(nonce);
    if images.intent_bytes().iter().any(|byte| *byte != 0) && facts.intent.is_none() {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    let (commit, pending) = match recovery_step(facts.commit, facts.intent, facts.slots) {
        RecoveryStep::Committed(commit) if !allow_pending || facts.intent.is_none() => {
            (commit, false)
        }
        step if allow_pending => (pending::previous(&images, &facts, step, nonce)?, true),
        _ => return Err(FixedControlError::Invalid(FixedControlProblem::Busy)),
    };
    let record = committed::read(&images, &facts, commit)?;
    Ok((record, commit, pending))
}
