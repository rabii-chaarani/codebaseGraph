mod cursor;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_admission::RootOriginBinding;
use crate::storage::maintenance_legacy_stream::{
    protocol::header::{
        extent::{StreamCheckpoint, StreamExtent},
        intent::StreamIntent,
        record::LegacyStreamHeader,
    },
    step::action::InitialStream,
};

pub(super) fn header(
    stream_len: u64,
    payload: Option<&[u8]>,
    scope: &RootOriginBinding,
    initial: InitialStream,
) -> Result<LegacyStreamHeader, FixedControlError> {
    if stream_len != 0 || !cursor::matches(payload, scope, &initial.cursor) {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(LegacyStreamHeader {
        cursor: initial.cursor,
        identity: initial.identity,
        intent: StreamIntent::start(),
        extent: StreamExtent::default(),
        checkpoint: StreamCheckpoint::default(),
    })
}
