mod observe;

use super::super::super::{stream, MemoryBox};
use crate::storage::maintenance::lifecycle::admission::{
    PreparedPrivateMetadata, RootOriginBinding,
};

pub(in crate::storage::maintenance::legacy::engine) use observe::observe_slot;

pub(in crate::storage::maintenance::legacy::engine) struct ObservedSlot {
    pub(in crate::storage::maintenance::legacy::engine) bound: BoundSlot,
    pub(in crate::storage::maintenance::legacy::engine) header:
        Option<MemoryBox<stream::LegacyStreamHeader>>,
}

pub(in crate::storage::maintenance::legacy::engine) struct BoundSlot {
    pub(in crate::storage::maintenance::legacy::engine) scope: RootOriginBinding,
    pub(in crate::storage::maintenance::legacy::engine) metadata:
        MemoryBox<PreparedPrivateMetadata>,
}

pub(in crate::storage::maintenance::legacy::engine::staging_job) struct ActiveSlot {
    pub(in crate::storage::maintenance::legacy::engine::staging_job) bound: BoundSlot,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) header:
        MemoryBox<stream::LegacyStreamHeader>,
}
