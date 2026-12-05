mod apply;
pub(in crate::storage::maintenance_legacy_stream::step) mod effect;

use super::result::Outcome;
use crate::storage::maintenance_admission::{PreparedControlUpdate, PreparedPrivateMetadata};
use crate::storage::maintenance_budget::{MemoryBox, MemoryReservation};
use crate::storage::maintenance_legacy_stream::protocol::header::record::LegacyStreamHeader;
use effect::StreamEffect;

pub(crate) struct PreparedLegacyStreamStep {
    pub(super) metadata: MemoryBox<PreparedPrivateMetadata>,
    pub(super) control: MemoryBox<PreparedControlUpdate>,
    pub(super) effect: StreamEffect,
    pub(super) header: Option<LegacyStreamHeader>,
    pub(super) outcome: Option<Outcome>,
    pub(super) _floor: MemoryReservation,
}
