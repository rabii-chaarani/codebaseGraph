use super::{CleanupMemory, MemoryReservation};
use crate::storage::maintenance::collection::budget::ResourceLimit;
use std::sync::atomic::Ordering;

impl CleanupMemory {
    pub(crate) fn reserve(&self, bytes: usize) -> Result<MemoryReservation, ResourceLimit> {
        let account = self.account();
        let mut old = account.used.load(Ordering::Relaxed);
        loop {
            let new = old
                .checked_add(bytes)
                .ok_or(ResourceLimit::ArithmeticOverflow)?;
            if new > account.limit {
                return Err(ResourceLimit::CeilingExceeded);
            }
            match account
                .used
                .compare_exchange_weak(old, new, Ordering::AcqRel, Ordering::Relaxed)
            {
                Ok(_) => {
                    account.peak.fetch_max(new, Ordering::Relaxed);
                    return Ok(MemoryReservation {
                        memory: self.clone(),
                        bytes,
                    });
                }
                Err(current) => old = current,
            }
        }
    }
}
