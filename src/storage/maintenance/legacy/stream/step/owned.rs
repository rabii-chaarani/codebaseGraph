mod apply;
pub(in crate::storage::maintenance::legacy::stream::step) mod effect;

use super::result::Outcome;
use crate::storage::maintenance::legacy::stream::protocol::header::record::LegacyStreamHeader;
use effect::StreamEffect;
use {
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};
use {
    crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate,
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
};

pub(crate) struct PreparedLegacyStreamStep {
    pub(super) metadata: MemoryBox<PreparedPrivateMetadata>,
    pub(super) control: MemoryBox<PreparedControlUpdate>,
    pub(super) effect: StreamEffect,
    pub(super) header: Option<LegacyStreamHeader>,
    pub(super) outcome: Option<Outcome>,
    pub(super) _floor: MemoryReservation,
}
