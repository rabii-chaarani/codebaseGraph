use std::alloc::Layout;
use std::sync::Arc;

use crate::storage::inventory::MaintenanceTarget;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

mod accounting;

/// Reservation is established before cloning the selected paths. The original
/// selector/runtime is caller infrastructure; this owned copy is cleanup data.
pub(crate) struct AccountedMaintenanceTarget {
    target: MaintenanceTarget,
    _reservation: MemoryReservation,
    _arc_reservation: Option<MemoryReservation>,
}

impl AccountedMaintenanceTarget {
    pub(crate) fn target(&self) -> &MaintenanceTarget {
        &self.target
    }

    pub(super) fn accepts_legacy_confirmation(&self) -> bool {
        self.target.direct_pair.is_none()
    }

    pub(super) fn into_shared(
        mut self,
        memory: &CleanupMemory,
    ) -> Result<Arc<Self>, ResourceLimit> {
        let layout = Layout::new::<[usize; 2]>()
            .extend(Layout::new::<Self>())
            .map_err(|_| ResourceLimit::ArithmeticOverflow)?
            .0
            .pad_to_align();
        // Retain Arc's control words together with this target's owned buffers.
        self._arc_reservation = Some(memory.reserve(layout.size())?);
        Ok(Arc::new(self))
    }
}
