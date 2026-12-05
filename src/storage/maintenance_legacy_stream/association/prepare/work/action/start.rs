use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_admission::{PreparedPrivateMetadata, RootOriginBinding};
use crate::storage::maintenance_candidate::idle_control_cursor;
use crate::storage::maintenance_legacy_stream::{
    protocol::header::kind::LegacyStreamKind, source::StreamSource,
    step::action::LegacyStreamAction,
};

pub(super) fn prepare(
    metadata: &PreparedPrivateMetadata,
    scope: &RootOriginBinding,
    source: StreamSource,
    context: [u8; 32],
) -> Result<LegacyStreamAction, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    if metadata.stream_len() != 0 {
        return Err(invalid());
    }
    let cursor = idle_control_cursor(metadata.payload().ok_or_else(invalid)?, *scope)
        .map_err(|_| invalid())?
        .ok_or_else(invalid)?
        .encode();
    Ok(match source {
        StreamSource::Closed(source) => LegacyStreamAction::Start {
            cursor,
            source,
            context,
            kind: LegacyStreamKind::Association,
        },
        StreamSource::Active(source) => LegacyStreamAction::StartActive {
            cursor,
            source,
            context,
        },
    })
}
