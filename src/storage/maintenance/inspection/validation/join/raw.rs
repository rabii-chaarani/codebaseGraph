use crate::storage::maintenance::inspection::validation::{
    CleanupMemory, RawRowsMatch, ReplayEvents, ValidationIssue,
};

use super::partition;

mod collision;
mod fill;
mod source;
mod step;
mod table;

/// All raw IDs, declared IDs and declared map keys participate in equality.
pub(crate) fn join_raw_rows<S: ReplayEvents + ?Sized>(
    source: &S,
    memory: &CleanupMemory,
    capacity: usize,
) -> Result<RawRowsMatch, ValidationIssue> {
    join_inner(source, memory, capacity, false)
}

pub(in crate::storage::maintenance::inspection::validation) fn join_inner<
    S: ReplayEvents + ?Sized,
>(
    source: &S,
    memory: &CleanupMemory,
    capacity: usize,
    forced: bool,
) -> Result<RawRowsMatch, ValidationIssue> {
    let _floor = memory.reserve(8192)?;
    let mut table = table::Table::new(memory, capacity)?;
    let input = source::Input {
        source,
        memory,
        forced,
    };
    let mut stats = RawRowsMatch::default();
    partition::visit(|prefix| step::inspect(&input, prefix, &mut table, &mut stats))?;
    stats.lookup_probes = table.probes.get();
    Ok(stats)
}
