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
        for index in super::super::super::probe_indices(&hash, self.capacity) {
            self.probe()?;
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
