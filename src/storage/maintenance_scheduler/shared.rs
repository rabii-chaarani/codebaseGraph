use crate::storage::maintenance_budget::{CleanupMemory, MemoryReservation};

use super::mailbox::Mailbox;

pub(super) struct Shared<A> {
    pub(super) mailbox: Mailbox,
    pub(super) admission: A,
    pub(super) memory: CleanupMemory,
    // Retains runtime/control/closure/explicit stack layout charge through join
    // and all driver/work disposal. This is requested-layout accounting, not RSS.
    pub(super) _reservation: MemoryReservation,
}
