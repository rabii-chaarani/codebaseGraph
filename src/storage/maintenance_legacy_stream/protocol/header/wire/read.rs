mod address;
mod geometry;
mod positions;
mod relationships;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_stream::protocol::state::StreamState;

pub(in crate::storage::maintenance_legacy_stream) fn state(
    bytes: &[u8],
) -> Result<StreamState, FixedControlError> {
    geometry::check(bytes)?;
    let (identity, intent) = address::read(bytes)?;
    let state = StreamState {
        identity,
        intent,
        extent: positions::read(bytes),
        checkpoint: positions::checkpoint(bytes),
    };
    relationships::check(state.extent, state.checkpoint, state.intent)?;
    Ok(state)
}
