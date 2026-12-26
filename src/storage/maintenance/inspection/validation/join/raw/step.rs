use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayEvents, ValidationIssue,
};

use super::super::partition;
use super::super::{route, Route};
use super::{collision, fill, source::Input, table::Table};

pub(super) fn inspect<S: ReplayEvents + ?Sized>(
    input: &Input<'_, S>,
    prefix: &partition::Prefix,
    table: &mut Table,
    stats: &mut RawRowsMatch,
) -> Result<partition::Visit, ValidationIssue> {
    let bucket = fill::replay(input, prefix, table, stats)?;
    match route(bucket, prefix, ValidationIssue::RawRowsDiffer)? {
        Route::Split => return Ok(partition::Visit::Split),
        Route::Collision(hash) => collision::verify(input, table, &hash, stats)?,
        Route::Verify => table.verify(input.source)?,
    }
    Ok(partition::Visit::Complete)
}
