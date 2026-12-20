use crate::storage::{
    locks::FixedControlScratch,
    maintenance::{
        collection::budget::{MemoryBox, MemoryReservation, ReservedBytes},
        lifecycle::admission::PreparedScopedInvalidation,
    },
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
