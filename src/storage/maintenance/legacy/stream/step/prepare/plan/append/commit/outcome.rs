mod ack;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::stream::step::prepare::plan::Outcome;
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::view::payload::FramePayload,
    crate::storage::maintenance::legacy::stream::protocol::header::extent::StreamCheckpoint,
    crate::storage::maintenance::legacy::stream::protocol::header::extent::StreamExtent,
    crate::storage::maintenance::legacy::stream::protocol::header::intent::StreamIntent,
};

pub(super) fn finish(
    intent: &mut StreamIntent,
    extent: &mut StreamExtent,
    checkpoint: &mut StreamCheckpoint,
    offset: u64,
    payload: FramePayload<'_>,
) -> Result<Outcome, FixedControlError> {
    if payload.kind.checkpoint() {
        intent.resume();
        extent.committed = extent.physical;
        checkpoint.offset = offset;
        checkpoint.len = payload.bytes.len() as u64;
        if payload.kind.is_staging_checkpoint() {
            checkpoint.ack = ack::staging(payload.bytes)?;
        }
        return Ok(Outcome::Checkpoint);
    }
    intent.await_checkpoint();
    if payload.kind.is_cache_certificate() {
        checkpoint.ack = ack::cache(payload.bytes)?;
    }
    Ok(Outcome::Data)
}
