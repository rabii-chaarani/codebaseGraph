use crate::storage::locks::FixedFileStamp;
use std::path::PathBuf;
use {
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};
use {
    crate::storage::maintenance::lifecycle::admission::PreparedScopedInvalidation,
    crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding,
};
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::closed::ClosedReceipts,
    crate::storage::maintenance::lifecycle::generation_gate::retirement::RemovedGeneration,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch,
};

/// Final cohort operation. Payload leaves have already been retired through the
/// caller's durable cohort journal; receipt/lock/root removal is indivisible in
/// authority and restartable through the outside-generation closed intent.
pub(crate) struct PreparedGenerationRootRemoval {
    pub(super) binding: MemoryBox<PreparedTargetBinding>,
    pub(super) scoped: MemoryBox<PreparedScopedInvalidation>,
    pub(super) storage: PathBuf,
    pub(super) records: ClosedReceipts,
    pub(super) current: FixedFileStamp,
    pub(super) proof_digest: [u8; 32],
    pub(super) scratch: MemoryBox<RemovalScratch>,
    pub(super) _floor: MemoryReservation,
}
pub(crate) enum GenerationRootOutcome {
    Removed { _removed: RemovedGeneration },
    RecoveredMissing,
}
