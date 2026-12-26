use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayEvents, ValidationIssue,
};

use super::super::partition::{Bucket, Prefix};
use super::{source::Input, table::Table};

pub(super) fn replay<S: ReplayEvents + ?Sized>(
    input: &Input<'_, S>,
    prefix: &Prefix,
    table: &mut Table,
    stats: &mut RawRowsMatch,
) -> Result<Bucket, ValidationIssue> {
    table.clear();
    let mut bucket = Bucket::new();
    input.replay(stats, |event| {
        let hash = input.hash(event)?;
        if !prefix.matches(&hash) {
            return Ok(());
        }
        bucket.observe(hash);
        match table.find(input.source, event, hash)? {
            Ok(index) => table.apply(index, event, hash)?,
            Err(index) if index < table.capacity => table.apply(index, event, hash)?,
            Err(_) => bucket.overflow = true,
        }
        Ok(())
    })?;
    Ok(bucket)
}
