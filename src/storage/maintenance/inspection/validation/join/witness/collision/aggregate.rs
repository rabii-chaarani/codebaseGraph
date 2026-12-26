use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayWitnesses, ValidationIssue,
};

use super::{Input, WitnessTable};

mod selected;

/// Replacing keys during selection writes dense slots. Replay by exact scan so
/// multiplicity is independent of the order those slots were selected.
pub(super) fn keys<R: ReplayWitnesses + ?Sized>(
    input: &Input<'_, R>,
    table: &mut WitnessTable<R::Key>,
    bucket: &[u8; 32],
    selected: usize,
    stats: &mut RawRowsMatch,
) -> Result<(), ValidationIssue> {
    input.each(stats, |event| {
        let hash = input.hash(event)?;
        if &hash == bucket {
            selected::apply(input, table, event, hash, selected)?;
        }
        Ok(())
    })
}
