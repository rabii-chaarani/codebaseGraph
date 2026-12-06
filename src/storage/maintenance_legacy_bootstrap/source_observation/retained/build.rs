use super::{Headers, Pins, PreparedSourceObservation};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox, MemoryReservation};
use crate::storage::maintenance_legacy_guard::PreparedSourceObservationData;

pub(super) fn boxed(
    data: PreparedSourceObservationData,
    pins: Pins,
    headers: Headers,
    floor: MemoryReservation,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedSourceObservation>, FixedControlError> {
    MemoryBox::new(
        PreparedSourceObservation {
            observed: data.observed,
            recovery: data.recovery,
            pins,
            headers,
            _floor: floor,
        },
        memory,
    )
    .map_err(FixedControlError::Resource)
}
