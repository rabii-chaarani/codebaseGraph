pub(super) mod headers;
mod images;

use super::super::super::locks::FixedControlError;
use super::super::super::maintenance_budget::{CleanupMemory, MemoryBox, MemoryReservation};
use super::super::observation::Observation;
use super::PreparedSourceRecovery;
use std::fs::File;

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
