use super::CleanupMemory;
use std::sync::atomic::Ordering;

impl CleanupMemory {
    pub(crate) fn used(&self) -> usize {
        self.account().used.load(Ordering::Acquire)
    }
    pub(crate) fn peak(&self) -> usize {
        self.account().peak.load(Ordering::Acquire)
    }
    pub(crate) fn limit(&self) -> usize {
        self.account().limit
    }
}
