use super::MemoryReservation;
use crate::storage::maintenance::collection::budget::ResourceLimit;

impl MemoryReservation {
    pub(crate) fn split(&mut self, bytes: usize) -> Result<Self, ResourceLimit> {
        if bytes > self.bytes {
            return Err(ResourceLimit::CeilingExceeded);
        }
        self.bytes -= bytes;
        Ok(Self {
            memory: self.memory.clone(),
            bytes,
        })
    }
}
