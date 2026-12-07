mod advance;
mod state;

use super::{StagingPayloadCertificate, StagingProjectionCheckpoint, StagingRowWitness};
use crate::storage::maintenance::collection::budget::MemoryReservation;

pub(crate) const STAGING_ROWS_PER_BATCH: usize = 4;

pub(crate) struct StagingProjectionBatch {
    pub(crate) rows: [Option<StagingRowWitness>; STAGING_ROWS_PER_BATCH],
    pub(crate) checkpoint: StagingProjectionCheckpoint,
    pub(crate) certificate: Option<StagingPayloadCertificate>,
}
/// An ordinary advisory job; no writer/family/root/selector authority is held.
/// ACK only after the exact <=3840B row+checkpoint segment is durably committed
/// through the caller's real private publication transport.
pub(crate) struct StagingProjection {
    committed: StagingProjectionCheckpoint,
    pending: Option<StagingProjectionCheckpoint>,
    _floor: MemoryReservation,
}
