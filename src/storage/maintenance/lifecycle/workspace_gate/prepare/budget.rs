use crate::storage::locks::FixedControlScratch;
use crate::storage::maintenance::lifecycle::admission::PreparedScopedInvalidation;
use {
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

mod layout;
mod owners;
mod reserve;

pub(super) use reserve::reserve;

pub(super) struct Budget {
    pub(super) epoch: MemoryBox<PreparedScopedInvalidation>,
    pub(super) visit: ReservedBytes,
    pub(super) scratch: MemoryBox<FixedControlScratch>,
    pub(super) reservation: MemoryReservation,
}
