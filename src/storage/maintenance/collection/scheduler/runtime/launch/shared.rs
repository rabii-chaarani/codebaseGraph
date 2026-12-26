use std::sync::Arc;

use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

use super::super::super::mailbox::Mailbox;
use super::super::super::shared::Shared;
use super::super::super::MaintenanceHandle;
use super::LaunchOptions;

pub(super) fn allocate<A>(
    memory: CleanupMemory,
    admission: A,
    options: LaunchOptions,
    reservation: MemoryReservation,
) -> MaintenanceHandle<A> {
    let shared = Arc::new(Shared {
        mailbox: Mailbox::starting(
            options.binding,
            options.interval,
            options.confirmation,
            options.source,
        ),
        admission,
        memory,
        _reservation: reservation,
    });
    MaintenanceHandle { shared }
}
