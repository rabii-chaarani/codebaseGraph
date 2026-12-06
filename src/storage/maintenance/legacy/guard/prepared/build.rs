pub(super) mod headers;
mod images;

use super::super::observation::Observation;
use super::PreparedSourceRecovery;
use crate::storage::locks::FixedControlError;
use std::fs::File;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

/// Pending slot bytes are read after the snapshot call has returned, so the
/// two sets of fixed scratch buffers do not live on the worker stack together.
#[inline(never)]
pub(super) fn prepare_pending_source_recovery(
    gate: &File,
    state: &File,
    owner: &File,
    before: &Observation,
    floor: MemoryReservation,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedSourceRecovery>, FixedControlError> {
    let encoded = images::read(state, &before.binding.nonce)?;
    let (gate_header, owner_header) = headers::read(gate, owner)?;
    before.state_stamp.recheck(state)?;
    MemoryBox::new(
        PreparedSourceRecovery {
            before: *before,
            after: encoded.after,
            commit: encoded.commit,
            slot: encoded.slot,
            commit_image: encoded.commit_image,
            gate_header,
            owner_header,
            _floor: floor,
        },
        memory,
    )
    .map_err(FixedControlError::Resource)
}
