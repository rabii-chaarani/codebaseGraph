use crate::storage::maintenance::inspection::validation::{
    CleanupMemory, RawRowsMatch, ReplayWitnesses, ValidationIssue,
};

use super::inspect_partitions;

mod budget;
mod collision;
mod source;
mod step;
mod table;

/// Replay selected IDs through a charged table. Full hash collisions use
/// finite batches ordered by the complete domain and key, even at capacity one.
pub(crate) fn join_selected_witnesses<R: ReplayWitnesses + ?Sized>(
    r: &R,
    memory: &CleanupMemory,
    capacity: usize,
) -> Result<RawRowsMatch, ValidationIssue> {
    let _floor = budget::reserve::<R::Key>(memory, capacity)?;
    let mut table = table::WitnessTable::new(memory, capacity)?;
    let input = source::Input { replay: r, memory };
    let mut stats =
        inspect_partitions(|prefix, stats| step::inspect(&input, prefix, &mut table, stats))?;
    stats.lookup_probes = table.probes.get();
    Ok(stats)
}
