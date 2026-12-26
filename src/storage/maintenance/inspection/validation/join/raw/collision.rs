use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayEvents, ValidationIssue,
};

use super::{source::Input, table::Table};

mod select;
mod selected;

pub(super) fn verify<S: ReplayEvents + ?Sized>(
    input: &Input<'_, S>,
    table: &mut Table,
    hash: &[u8; 32],
    stats: &mut RawRowsMatch,
) -> Result<(), ValidationIssue> {
    let mut lower = None;
    loop {
        table.clear();
        if !select::keys(input, table, hash, lower, stats)? {
            return Ok(());
        }
        lower = select::largest(input.source, table)?.map(|(_, row)| row);
        // Aggregate every event for the selected exact keys after selection.
        selected::aggregate(input, table, hash, stats)?;
        table.verify(input.source)?;
        stats.collision_batch()?;
    }
}
