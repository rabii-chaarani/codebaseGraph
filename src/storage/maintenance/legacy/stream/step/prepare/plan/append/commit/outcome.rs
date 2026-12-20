mod ack;

use crate::storage::{
    locks::FixedControlError,
    maintenance::legacy::stream::{
        protocol::{
            frame::view::payload::FramePayload,
            header::{
                extent::{StreamCheckpoint, StreamExtent},
                intent::StreamIntent,
            },
        },
        step::prepare::plan::Outcome,
    },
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
