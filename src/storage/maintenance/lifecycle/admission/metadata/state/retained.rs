use super::super::super::{BoundConfiguration, MemoryBox, MemoryReservation, PreparedEpoch};

pub(in crate::storage::maintenance::lifecycle::admission) struct RetainedPreparation {
    pub(in crate::storage::maintenance::lifecycle::admission) _epoch: MemoryBox<PreparedEpoch>,
    pub(in crate::storage::maintenance::lifecycle::admission) _binding:
        MemoryBox<BoundConfiguration>,
    pub(in crate::storage::maintenance::lifecycle::admission) _floor: MemoryReservation,
}
