mod assemble;
mod bind;

pub(super) use assemble::assemble;

use super::super::super::{
    BoundConfiguration, FixedControlScratch, MemoryBox, MemoryReservation, PreparedEpoch,
    ReferenceDomain, ReservedBytes,
};

pub(super) struct Initial {
    pub(super) binding: MemoryBox<BoundConfiguration>,
    pub(super) floor: MemoryReservation,
    pub(super) domain: ReferenceDomain,
    pub(super) scratch: MemoryBox<FixedControlScratch>,
    pub(super) read: ReservedBytes,
    pub(super) epoch: MemoryBox<PreparedEpoch>,
}
