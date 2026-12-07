mod cursor;
mod outcome;
mod verify;

use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::record::LegacyStreamFrame,
    crate::storage::maintenance::legacy::stream::protocol::state::StreamState,
};
use {
    crate::storage::maintenance::legacy::stream::step::prepare::plan::PlannedEffect,
    crate::storage::maintenance::legacy::stream::step::prepare::plan::StreamEffect,
};

pub(in crate::storage::maintenance::legacy::stream::step::prepare::plan) fn finish(
    state: &mut StreamState,
    len: u64,
    frame: LegacyStreamFrame,
) -> Result<PlannedEffect, FixedControlError> {
    let link = frame.link();
    let payload = frame.content();
    let fingerprint = payload.fingerprint(link.length, link.digest);
    verify::verify(
        state.intent.pending_frame(),
        state.extent.physical,
        state.identity.context,
        link,
        fingerprint,
    )?;
    let offset = cursor::advance(&mut state.extent.physical, len, fingerprint)?;
    state.intent.clear_pending();
    let outcome = outcome::finish(
        &mut state.intent,
        &mut state.extent,
        &mut state.checkpoint,
        offset,
        payload,
    )?;
    let wire = frame.bytes;
    Ok(PlannedEffect {
        effect: StreamEffect::Append { offset, wire },
        outcome,
    })
}
