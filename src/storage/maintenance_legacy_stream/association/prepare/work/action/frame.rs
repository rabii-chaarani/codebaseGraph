mod payload;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::association::state::AssociationTransportState;
use crate::storage::maintenance_legacy_stream::{
    protocol::frame::kind::LegacyFrameKind, protocol::header::record::LegacyStreamHeader,
    step::action::LegacyStreamAction,
};

pub(super) fn prepare(
    header: &LegacyStreamHeader,
    transport: &AssociationTransportState,
    memory: &CleanupMemory,
) -> Result<LegacyStreamAction, FixedControlError> {
    let kind = header.pending_kind().unwrap_or_else(|| {
        if header.awaits_checkpoint() {
            LegacyFrameKind::AssociationCheckpoint
        } else {
            LegacyFrameKind::CacheCertificate
        }
    });
    let frame = payload::frame(
        kind,
        header.identity.context,
        header.extent.physical,
        transport,
        memory,
    )?;
    if header.pending() {
        Ok(LegacyStreamAction::FinishAppend(frame))
    } else {
        Ok(LegacyStreamAction::BeginAppend(frame))
    }
}
