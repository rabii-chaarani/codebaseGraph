mod admissible;
mod evidence;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::step::prepare::plan::{
    Outcome, PlannedEffect, StreamEffect,
};
use crate::storage::maintenance_legacy_stream::{
    header::record::LegacyStreamHeader,
    protocol::frame::view::{link::FrameLink, payload::FramePayload},
};

pub(in crate::storage::maintenance_legacy_stream::step::prepare::plan) fn begin(
    header: &mut LegacyStreamHeader,
    link: FrameLink,
    frame: FramePayload<'_>,
) -> Result<PlannedEffect, FixedControlError> {
    if !(header.intent.running()
        || header.intent.awaiting()
        || header.intent.done() && frame.kind.is_native_cohort())
    {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    header
        .extent
        .physical
        .verify(header.identity.context, link)?;
    evidence::check(&header.identity, frame)?;
    admissible::check(
        header.intent.phase,
        header.identity.is_staging(),
        frame.kind,
    )?;
    header.intent.begin(frame.kind, link);
    Ok(PlannedEffect {
        effect: StreamEffect::None,
        outcome: Outcome::Intent,
    })
}
