pub(super) mod collection;
pub(super) mod events;
mod paths;
pub(super) mod pending;
mod stream;
pub(super) mod window;

use std::collections::BTreeSet;

pub(crate) const MAX_PENDING_PATHS: usize = 4_096;

const MAX_PENDING_PATH_BYTES: usize = 1024 * 1024;

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct WatchChangeBatch {
    pub(crate) paths: BTreeSet<String>,
    pub(crate) event_count: usize,
    pub(crate) full_rescan: bool,
    pub(crate) configuration_changed: bool,
    pub(crate) overflow_count: usize,
    pub(crate) filtered_event_count: usize,
    path_bytes: usize,
}
