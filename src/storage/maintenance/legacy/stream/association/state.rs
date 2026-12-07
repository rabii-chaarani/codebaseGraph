pub(super) mod result;

mod build;

use crate::storage::maintenance::legacy::stream::source::StreamSource;
use result::AssociationComplete;
use {
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};
use {
    crate::storage::maintenance::legacy::association::LegacyCacheCertificate,
    crate::storage::maintenance::legacy::association::LegacyCheckpoint,
};

/// Carries the producer's pending certificate and completion handles until
/// the matching durable stream step commits.
pub(in crate::storage) struct AssociationTransportState {
    pub(super) source: StreamSource,
    pub(super) context: [u8; 32],
    pub(super) pending: Option<LegacyCacheCertificate>,
    pub(super) checkpoint: Option<LegacyCheckpoint>,
    pub(super) completed: Option<MemoryBox<AssociationComplete>>,
    pub(super) reset_complete: bool,
    _floor: MemoryReservation,
}

impl AssociationTransportState {
    pub(in crate::storage) fn has_completed(&self) -> bool {
        self.completed.is_some()
    }
}
