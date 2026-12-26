mod observe;
mod reset;

use super::super::MemoryBox;

/// Persistent offslot preparation is owned by the joined controller, never by
/// the dispatcher or a global/thread-local registry. Durable checkpoints remain
/// the restart authority; this is only a bounded warm preparation cache.
#[derive(Default)]
pub(crate) struct CandidatePreparationState {
    binding: Option<[u8; 32]>,
    pub(in crate::storage::maintenance::collection::candidate) legacy_interest: bool,
    pub(super) legacy_metadata: Option<(
        u64,
        Option<crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource>,
    )>,
    pub(in crate::storage::maintenance::collection::candidate) legacy_jobs:
        crate::storage::maintenance::legacy::engine::LegacyPreparationState,
    pub(in crate::storage::maintenance::collection::candidate) backup:
        crate::storage::maintenance::collection::backup::BackupPreparationState,
    pub(in crate::storage::maintenance::collection::candidate) generations:
        crate::storage::maintenance::collection::generation_engine::GenerationPreparationState,
    pub(super) legacy: Option<
        MemoryBox<crate::storage::maintenance::legacy::association::LegacyAssociationPreparation>,
    >,
    pub(super) association:
        Option<MemoryBox<crate::storage::maintenance::legacy::association::LegacyAssociation>>,
}
