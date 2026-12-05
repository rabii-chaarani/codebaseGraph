use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::association::state::AssociationTransportState;
use crate::storage::maintenance_legacy_stream::{
    position::StreamPosition,
    protocol::frame::{kind::LegacyFrameKind, record::LegacyStreamFrame},
};

pub(super) fn frame(
    kind: LegacyFrameKind,
    context: [u8; 32],
    position: StreamPosition,
    transport: &AssociationTransportState,
    memory: &CleanupMemory,
) -> Result<LegacyStreamFrame, FixedControlError> {
    let _floor = memory.reserve(8192).map_err(FixedControlError::Resource)?;
    encode(kind, context, position, transport, memory)
}

fn encode(
    kind: LegacyFrameKind,
    context: [u8; 32],
    position: StreamPosition,
    transport: &AssociationTransportState,
    memory: &CleanupMemory,
) -> Result<LegacyStreamFrame, FixedControlError> {
    let encode = |payload: &[u8]| {
        LegacyStreamFrame::new(
            kind,
            context,
            position.sequence,
            position.digest,
            payload,
            memory,
        )
    };
    match kind {
        LegacyFrameKind::CacheCertificate => cache_payload(transport, encode),
        LegacyFrameKind::AssociationCheckpoint => checkpoint_payload(transport, encode),
        _ => Err(invalid()),
    }
}

fn cache_payload(
    transport: &AssociationTransportState,
    encode: impl FnOnce(&[u8]) -> Result<LegacyStreamFrame, FixedControlError>,
) -> Result<LegacyStreamFrame, FixedControlError> {
    let mut bytes = [0; 768];
    transport.pending.ok_or_else(invalid)?.encode(&mut bytes);
    encode(&bytes)
}

fn checkpoint_payload(
    transport: &AssociationTransportState,
    encode: impl FnOnce(&[u8]) -> Result<LegacyStreamFrame, FixedControlError>,
) -> Result<LegacyStreamFrame, FixedControlError> {
    let mut bytes = [0; 2048];
    transport
        .checkpoint
        .as_ref()
        .ok_or_else(invalid)?
        .encode(&mut bytes);
    encode(&bytes)
}

fn invalid() -> FixedControlError {
    FixedControlError::Invalid(FixedControlProblem::InvalidRecord)
}
