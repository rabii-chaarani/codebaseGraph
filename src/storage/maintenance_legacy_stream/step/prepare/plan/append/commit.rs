mod cursor;
mod outcome;
mod verify;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_stream::step::prepare::plan::{PlannedEffect, StreamEffect};
use crate::storage::maintenance_legacy_stream::{
    protocol::frame::record::LegacyStreamFrame, protocol::header::record::LegacyStreamHeader,
};

pub(in crate::storage::maintenance_legacy_stream::step::prepare::plan) fn finish(
    header: &mut LegacyStreamHeader,
    len: u64,
    frame: LegacyStreamFrame,
) -> Result<PlannedEffect, FixedControlError> {
    let link = frame.link();
    let payload = frame.content();
    verify::verify(
        &header.intent,
        header.extent.physical,
        header.identity.context,
        link,
        payload.kind,
    )?;
    let offset = cursor::advance(&mut header.extent.physical, len, link)?;
    header.intent.clear_pending();
    let outcome = outcome::finish(
        &mut header.intent,
        &mut header.extent,
        &mut header.checkpoint,
        offset,
        payload,
    )?;
    Ok(PlannedEffect {
        effect: StreamEffect::Append { offset, frame },
        outcome,
    })
}
