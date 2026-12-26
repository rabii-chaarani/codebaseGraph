use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayWitnesses, ValidationIssue,
};

use super::{Input, WitnessTable};
use std::cmp::Ordering;

mod candidate;

pub(super) fn keys<R: ReplayWitnesses + ?Sized>(
    input: &Input<'_, R>,
    table: &mut WitnessTable<R::Key>,
    bucket: &[u8; 32],
    lower: Option<(u64, R::Key)>,
    stats: &mut RawRowsMatch,
) -> Result<usize, ValidationIssue> {
    let mut selected = 0;
    input.each(stats, |event| {
        let hash = input.hash(event)?;
        if &hash == bucket {
            candidate::observe(input, table, event, hash, lower, &mut selected)?;
        }
        Ok(())
    })?;
    Ok(selected)
}

pub(super) fn largest<R: ReplayWitnesses + ?Sized>(
    input: &Input<'_, R>,
    table: &WitnessTable<R::Key>,
    count: usize,
) -> Result<usize, ValidationIssue> {
    let mut largest = 0;
    for index in 1..count {
        let current = table.get(index).address();
        let retained = table.get(largest).address();
        if input.order(current, retained)? == Ordering::Greater {
            largest = index;
        }
    }
    Ok(largest)
}
