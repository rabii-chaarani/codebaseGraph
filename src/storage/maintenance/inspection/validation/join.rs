pub(super) mod partition;
mod raw;
mod stats;
mod witness;

#[cfg(test)]
pub(super) use raw::join_inner;
pub(crate) use raw::join_raw_rows;

pub(crate) use witness::join_selected_witnesses;

use super::{RawRowsMatch, ValidationIssue};
use partition::{Bucket, Prefix, Visit};

fn probe_indices(hash: &[u8; 32], capacity: usize) -> impl Iterator<Item = usize> {
    let start = (u64::from_le_bytes(hash[..8].try_into().unwrap()) % capacity as u64) as usize;
    (start..capacity).chain(0..start)
}

fn inspect_partitions(
    mut inspect: impl FnMut(&Prefix, &mut RawRowsMatch) -> Result<Visit, ValidationIssue>,
) -> Result<RawRowsMatch, ValidationIssue> {
    let mut stats = RawRowsMatch::default();
    partition::visit(|prefix| inspect(prefix, &mut stats))?;
    Ok(stats)
}

enum Route {
    Split,
    Collision([u8; 32]),
    Verify,
}

fn route(
    bucket: Bucket,
    prefix: &Prefix,
    missing: ValidationIssue,
) -> Result<Route, ValidationIssue> {
    if bucket.needs_split() && prefix.can_split() {
        return Ok(Route::Split);
    }
    if bucket.overflow {
        return Ok(Route::Collision(bucket.first.ok_or(missing)?));
    }
    Ok(Route::Verify)
}

#[test]
fn probing_wraps_exactly_once() {
    let mut hash = [0; 32];
    hash[0] = 2;
    assert_eq!(probe_indices(&hash, 3).collect::<Vec<_>>(), [2, 0, 1]);
}
