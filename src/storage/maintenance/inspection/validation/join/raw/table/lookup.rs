use crate::storage::maintenance::inspection::validation::{
    compare, ByteSource, JoinEvent, ValidationIssue,
};

use super::Table;
use std::cmp::Ordering;

mod probe;

impl Table {
    pub(in crate::storage::maintenance::inspection::validation::join::raw) fn find<
        S: ByteSource + ?Sized,
    >(
        &self,
        source: &S,
        event: JoinEvent,
        hash: [u8; 32],
    ) -> Result<Result<usize, usize>, ValidationIssue> {
        let start =
            (u64::from_le_bytes(hash[..8].try_into().unwrap()) % self.capacity as u64) as usize;
        for delta in 0..self.capacity {
            self.probe()?;
            let index = (start + delta) % self.capacity;
            let row = self.row(index);
            if !row.occupied {
                // Buckets have no deletion holes: insertion uses this first
                // empty slot, and collision selection replaces only FULL
                // tables. Therefore the key cannot occur beyond this empty.
                return Ok(Err(index));
            }
            if row.domain == event.domain
                && row.hash == hash
                && compare(source, row.id, event.id)? == Ordering::Equal
            {
                return Ok(Ok(index));
            }
        }
        Ok(Err(self.capacity))
    }
}
