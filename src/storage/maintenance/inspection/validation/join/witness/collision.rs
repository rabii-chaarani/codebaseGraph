use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayWitnesses, ValidationIssue,
};

use super::{source::Input, table::WitnessTable};

mod aggregate;
mod select;

pub(super) fn verify<R: ReplayWitnesses + ?Sized>(
    input: &Input<'_, R>,
    table: &mut WitnessTable<R::Key>,
    bucket: &[u8; 32],
    stats: &mut RawRowsMatch,
) -> Result<(), ValidationIssue> {
    let mut lower = None;
    loop {
        table.clear();
        let selected = select::keys(input, table, bucket, lower, stats)?;
        if selected == 0 {
            return Ok(());
        }
        aggregate::keys(input, table, bucket, selected, stats)?;
        table.verify(input)?;
        let largest = select::largest(input, table, selected)?;
        lower = Some(table.get(largest).address());
        stats.collision_batch()?;
    }
}
