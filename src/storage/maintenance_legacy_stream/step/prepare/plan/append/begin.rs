mod admissible;
mod evidence;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::step::prepare::plan::{
    Outcome, PlannedEffect, StreamEffect,
};
use crate::storage::maintenance_legacy_stream::{
    protocol::frame::view::{link::FrameLink, payload::FramePayload},
    protocol::state::StreamState,
};

pub(in crate::storage::maintenance_legacy_stream::step::prepare::plan) fn begin(
    state: &mut StreamState,
    link: FrameLink,
    frame: FramePayload<'_>,
) -> Result<PlannedEffect, FixedControlError> {
    if !(state.intent.running()
        || state.intent.awaiting()
        || state.intent.done() && frame.kind.is_native_cohort())
    {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    state.extent.physical.verify(state.identity.context, link)?;
    evidence::check(&state.identity, frame)?;
    admissible::check(
        state.intent.phase,
        state.identity.is_staging(),
        frame.kind.append_role(),
    )?;
    state
        .intent
        .begin(frame.fingerprint(link.length, link.digest));
    Ok(PlannedEffect {
        effect: StreamEffect::None,
        outcome: Outcome::Intent,
    })
}
