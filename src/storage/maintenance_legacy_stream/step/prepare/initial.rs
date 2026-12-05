mod new;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_admission::{PreparedPrivateMetadata, RootOriginBinding};
use crate::storage::maintenance_legacy_stream::{
    protocol::header::record::LegacyStreamHeader, step::action::LegacyStreamAction,
};

pub(super) fn read_or_start(
    metadata: &PreparedPrivateMetadata,
    scope: &RootOriginBinding,
    action: &LegacyStreamAction,
) -> Result<LegacyStreamHeader, FixedControlError> {
    let payload = metadata.payload();
    match action.initial() {
        Some(initial) => new::header(metadata.stream_len(), payload, scope, initial),
        None => LegacyStreamHeader::decode(payload.ok_or(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ))?),
    }
}
