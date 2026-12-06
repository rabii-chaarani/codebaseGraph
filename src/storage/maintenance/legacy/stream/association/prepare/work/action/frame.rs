mod payload;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::stream::association::state::AssociationTransportState;
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::fingerprint,
    crate::storage::maintenance::legacy::stream::protocol::frame::kind::LegacyFrameKind,
    crate::storage::maintenance::legacy::stream::protocol::frame::record::LegacyStreamFrame,
    crate::storage::maintenance::legacy::stream::protocol::state::StreamState,
    crate::storage::maintenance::legacy::stream::step::action::LegacyStreamAction,
};

pub(super) fn prepare(
    state: &StreamState,
    transport: &AssociationTransportState,
    memory: &CleanupMemory,
) -> Result<LegacyStreamAction, FixedControlError> {
    let kind = fingerprint::association_kind(state.intent.pending_frame(), state.intent.awaiting());
    let frame = encode(state, transport, kind, memory)?;
    if state.intent.pending() {
        Ok(LegacyStreamAction::FinishAppend(frame))
    } else {
        Ok(LegacyStreamAction::BeginAppend(frame))
    }
}

fn encode(
    state: &StreamState,
    transport: &AssociationTransportState,
    kind: LegacyFrameKind,
    memory: &CleanupMemory,
) -> Result<LegacyStreamFrame, FixedControlError> {
    let _floor = memory.reserve(8192).map_err(FixedControlError::Resource)?;
    let encode = |payload: &[u8]| {
        LegacyStreamFrame::new(
            kind,
            state.identity.context,
            state.extent.physical.sequence,
            state.extent.physical.digest,
            payload,
            memory,
        )
    };
    match kind {
        LegacyFrameKind::CacheCertificate => payload::cache(transport, encode),
        LegacyFrameKind::AssociationCheckpoint => payload::checkpoint(transport, encode),
        _ => Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        )),
    }
}
