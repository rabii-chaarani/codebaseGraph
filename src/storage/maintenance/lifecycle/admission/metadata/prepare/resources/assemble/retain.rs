use super::super::super::super::super::{
    BoundConfiguration, MemoryBox, MemoryReservation, PreparedEpoch,
};
use super::super::super::super::state::RetainedPreparation;

pub(super) fn resources(
    binding: MemoryBox<BoundConfiguration>,
    epoch: MemoryBox<PreparedEpoch>,
    floor: MemoryReservation,
) -> RetainedPreparation {
    RetainedPreparation {
        _epoch: epoch,
        _binding: binding,
        _floor: floor,
    }
}
