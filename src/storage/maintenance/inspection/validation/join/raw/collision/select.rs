use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayEvents, ValidationIssue,
};

use super::super::table::Row;
use super::{Input, Table};
mod extreme;

pub(super) use extreme::largest;

mod candidate;

pub(super) fn keys<S: ReplayEvents + ?Sized>(
    input: &Input<'_, S>,
    table: &mut Table,
    hash: &[u8; 32],
    lower: Option<Row>,
    stats: &mut RawRowsMatch,
) -> Result<bool, ValidationIssue> {
    let mut added = false;
    input.replay(stats, |event| {
        let seen = input.hash(event)?;
        if &seen == hash {
            added |= candidate::observe(input.source, table, event, seen, lower)?;
        }
        Ok(())
    })?;
    Ok(added)
}
