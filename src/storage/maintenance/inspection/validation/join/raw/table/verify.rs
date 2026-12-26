use crate::storage::maintenance::inspection::validation::{ByteSource, ValidationIssue};

use super::Table;
mod row;

impl Table {
    pub(in crate::storage::maintenance::inspection::validation::join::raw) fn verify<
        S: ByteSource + ?Sized,
    >(
        &self,
        source: &S,
    ) -> Result<(), ValidationIssue> {
        for i in 0..self.capacity {
            let r = self.row(i);
            if !r.occupied {
                continue;
            }
            row::check(source, r)?;
        }
        Ok(())
    }
}
