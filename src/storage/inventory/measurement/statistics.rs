//! Aggregate counts for the observed storage categories. Empty buckets have
//! never observed an entry. Once an observed size is unknown or overflows, later
//! entries cannot restore a known total.

mod account;

pub(super) const ACTIVE_GRAPH: usize = 0;
pub(super) const ACTIVE_CACHE: usize = 1;
pub(super) const LEASED_GENERATION: usize = 2;
pub(super) const LIVE_RUN: usize = 3;
pub(super) const RECOVERY: usize = 4;
pub(super) const TEMPORARY: usize = 5;
pub(super) const LEGACY: usize = 6;
pub(super) const COORDINATION: usize = 8;
pub(super) const UNKNOWN: usize = 9;
#[derive(Clone, Copy, Default)]
pub(crate) struct Bucket {
    pub logical: Option<u64>,
    pub allocated: Option<u64>,
    seen: bool,
}
#[derive(Clone, Copy, Default)]
pub(crate) struct Measurement {
    pub total: Bucket,
    pub retained: Bucket,
    pub deferred: Bucket,
    pub unknown: Bucket,
    pub categories: [Bucket; 10],
    pub complete: bool,
    pub references_complete: bool,
    pub resource_limited: bool,
    pub allocation_unknown: bool,
    pub unknown_entries: bool,
}
