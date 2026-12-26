use std::fs::Metadata;

use super::{Bucket, Measurement, UNKNOWN};
use crate::storage::inventory::metadata::allocation;

fn add(bucket: &mut Bucket, logical: u64, allocated: Option<u64>) {
    if !bucket.seen {
        bucket.logical = Some(logical);
        bucket.allocated = allocated;
        bucket.seen = true;
    } else {
        bucket.logical = bucket.logical.and_then(|total| total.checked_add(logical));
        bucket.allocated = bucket
            .allocated
            .zip(allocated)
            .and_then(|(total, value)| total.checked_add(value));
    }
}

impl Measurement {
    pub(in crate::storage::inventory::measurement) fn account(
        &mut self,
        metadata: &Metadata,
        category: usize,
        disposition: usize,
    ) {
        if category == UNKNOWN {
            self.complete = false;
            self.unknown_entries = true;
        }
        let allocation = allocation(metadata);
        if allocation.is_none() {
            self.complete = false;
            self.allocation_unknown = true;
        }
        add(&mut self.total, metadata.len(), allocation);
        add(&mut self.categories[category], metadata.len(), allocation);
        match disposition {
            0 => add(&mut self.retained, metadata.len(), allocation),
            1 => add(&mut self.deferred, metadata.len(), allocation),
            _ => add(&mut self.unknown, metadata.len(), allocation),
        }
    }
}
