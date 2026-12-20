use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayWitnesses, ValidationIssue,
};

use super::super::partition;
use super::super::{route, Route};
use super::{collision, source::Input, table::WitnessTable};

mod fill;

pub(super) fn inspect<S: ReplayWitnesses + ?Sized>(
    input: &Input<'_, S>,
    prefix: &partition::Prefix,
    table: &mut WitnessTable<S::Key>,
    stats: &mut RawRowsMatch,
) -> Result<partition::Visit, ValidationIssue> {
    let bucket = fill::replay(input, prefix, table, stats)?;
    match route(bucket, prefix, ValidationIssue::Schema)? {
        Route::Split => return Ok(partition::Visit::Split),
        Route::Collision(hash) => collision::verify(input, table, &hash, stats)?,
        Route::Verify => table.verify(input)?,
    }
    Ok(partition::Visit::Complete)
}
