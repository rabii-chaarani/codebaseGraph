use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayWitnesses, ValidationIssue,
};

use super::super::super::partition::{Bucket, Prefix};
use super::{Input, WitnessTable};

pub(super) fn replay<R: ReplayWitnesses + ?Sized>(
    input: &Input<'_, R>,
    prefix: &Prefix,
    table: &mut WitnessTable<R::Key>,
    stats: &mut RawRowsMatch,
) -> Result<Bucket, ValidationIssue> {
    table.clear();
    let mut bucket = Bucket::new();
    input.each(stats, |event| {
        let hash = input.hash(event)?;
        if !prefix.matches(&hash) {
            return Ok(());
        }
        bucket.observe(hash);
        match table.find(input, event, hash)? {
            Ok(index) => table.apply(input, index, event, hash)?,
            Err(index) if index < table.capacity => table.apply(input, index, event, hash)?,
            _ => bucket.overflow = true,
        }
        Ok(())
    })?;
    Ok(bucket)
}
