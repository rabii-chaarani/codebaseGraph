use super::{Outcome, PlannedEffect, StreamEffect};
use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::protocol::header::{
    intent::StreamIntent, phase::Phase,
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
