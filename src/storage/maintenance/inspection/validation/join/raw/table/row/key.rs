use crate::storage::maintenance::inspection::validation::{
    compare, ByteSource, JoinEvent, ValidationIssue,
};

use super::Row;
use std::cmp::Ordering;

impl Row {
    pub(in crate::storage::maintenance::inspection::validation::join::raw) fn key(
        event: JoinEvent,
        hash: [u8; 32],
    ) -> Self {
        Self {
            occupied: true,
            domain: event.domain,
            hash,
            id: event.id,
            ..Self::default()
        }
    }

    pub(in crate::storage::maintenance::inspection::validation::join::raw) fn order<
        S: ByteSource + ?Sized,
    >(
        self,
        source: &S,
        other: Self,
    ) -> Result<Ordering, ValidationIssue> {
        if self.domain != other.domain {
            return Ok(self.domain.cmp(&other.domain));
        }
        compare(source, self.id, other.id)
    }
}
