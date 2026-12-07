use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayWitnesses, ValidationIssue,
};

use super::super::partition::{Prefix, Visit};
use super::{collision, source::Input, table::WitnessTable};

mod fill;

pub(super) fn inspect<S: ReplayWitnesses + ?Sized>(
    input: &Input<'_, S>,
    prefix: &Prefix,
    table: &mut WitnessTable<S::Key>,
    stats: &mut RawRowsMatch,
) -> Result<Visit, ValidationIssue> {
    let bucket = fill::replay(input, prefix, table, stats)?;
    if bucket.needs_split() && prefix.can_split() {
        return Ok(Visit::Split);
    }
    if bucket.overflow {
        let hash = bucket.first.ok_or(ValidationIssue::Schema)?;
        collision::verify(input, table, &hash, stats)?;
    } else {
        table.verify(input)?;
    }
    Ok(Visit::Complete)
}
