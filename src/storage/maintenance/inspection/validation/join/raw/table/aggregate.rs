use crate::storage::maintenance::inspection::validation::{JoinEvent, ValidationIssue};

use super::Row;
use super::Table;

mod fields;

impl Table {
    pub(in crate::storage::maintenance::inspection::validation::join::raw) fn apply(
        &mut self,
        index: usize,
        event: JoinEvent,
        hash: [u8; 32],
    ) -> Result<(), ValidationIssue> {
        let mut row = self.row(index);
        if !row.occupied {
            row = Row::key(event, hash);
        }
        fields::apply(&mut row, event.kind)?;
        self.put(index, row);
        Ok(())
    }
}
