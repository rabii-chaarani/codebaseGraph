use super::{Outcome, PlannedEffect, StreamEffect};
use crate::storage::locks::{FixedControlError, FixedControlProblem};
use {
    crate::storage::maintenance::legacy::stream::protocol::header::intent::StreamIntent,
    crate::storage::maintenance::legacy::stream::protocol::header::phase::Phase,
};

pub(super) fn mark_done(
    intent: &mut StreamIntent,
    fully_committed: bool,
) -> Result<PlannedEffect, FixedControlError> {
    if !intent.running() || !fully_committed {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    intent.phase = Phase::Done;
    Ok(PlannedEffect {
        effect: StreamEffect::None,
        outcome: Outcome::Done,
    })
}
