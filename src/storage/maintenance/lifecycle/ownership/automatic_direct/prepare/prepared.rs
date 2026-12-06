use super::PreparedAutomaticDirect;
use {
    crate::storage::locks::encode_coordination_incarnation,
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedFileStamp,
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::lifecycle::ownership::automatic_direct::epoch::EpochImage,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
    crate::storage::maintenance::lifecycle::ownership::REFERENCE_EPOCH_SIZE,
};

pub(super) fn allocate(
    epoch: ReferenceEpoch,
    image: EpochImage,
    cohort_stamp: FixedFileStamp,
    floor: MemoryReservation,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedAutomaticDirect>, FixedControlError> {
    MemoryBox::new(
        PreparedAutomaticDirect {
            destination: epoch.record.scope.destination,
            artifact: epoch.record.root,
            writer: epoch.record.scope.writer,
            use_lock: epoch.record.use_lock,
            header: encode_coordination_incarnation(epoch.record.use_incarnation),
            epoch_stamp: image.stamp,
            cohort_stamp,
            epoch: image.bytes,
            read: [0; REFERENCE_EPOCH_SIZE],
            _floor: floor,
        },
        memory,
    )
    .map_err(FixedControlError::Resource)
}
