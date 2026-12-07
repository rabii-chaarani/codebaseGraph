use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayEvents, ValidationIssue,
};

use super::super::partition::{Prefix, Visit};
use super::{collision, fill, source::Input, table::Table};

pub(super) fn inspect<S: ReplayEvents + ?Sized>(
    input: &Input<'_, S>,
    prefix: &Prefix,
    table: &mut Table,
    stats: &mut RawRowsMatch,
) -> Result<Visit, ValidationIssue> {
    let bucket = fill::replay(input, prefix, table, stats)?;
    if bucket.needs_split() && prefix.can_split() {
        return Ok(Visit::Split);
    }
    if bucket.overflow {
        let hash = bucket.first.ok_or(ValidationIssue::RawRowsDiffer)?;
        collision::verify(input, table, &hash, stats)?;
    } else {
        table.verify(input.source)?;
    }
    Ok(Visit::Complete)
}
