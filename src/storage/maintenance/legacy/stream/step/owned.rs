mod apply;
pub(in crate::storage::maintenance::legacy::stream::step) mod effect;

use super::result::Outcome;
use crate::storage::maintenance::legacy::stream::protocol::header::record::LegacyStreamHeader;
use crate::storage::maintenance::{
    collection::budget::{MemoryBox, MemoryReservation},
    lifecycle::admission::{PreparedControlUpdate, PreparedPrivateMetadata},
};
use effect::StreamEffect;

pub(crate) struct PreparedLegacyStreamStep {
    pub(super) metadata: MemoryBox<PreparedPrivateMetadata>,
    pub(super) control: MemoryBox<PreparedControlUpdate>,
    pub(super) effect: StreamEffect,
    pub(super) header: Option<LegacyStreamHeader>,
    pub(super) outcome: Option<Outcome>,
    pub(super) _floor: MemoryReservation,
}
