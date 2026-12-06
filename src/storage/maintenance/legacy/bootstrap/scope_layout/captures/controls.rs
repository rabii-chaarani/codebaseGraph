mod confirmation;
pub(super) mod inspect;
mod selector;

use super::Entry;
use std::path::PathBuf;

pub(in crate::storage::maintenance::legacy::bootstrap) struct Controls {
    pub(in crate::storage::maintenance::legacy::bootstrap) confirmation_caches:
        [(PathBuf, Entry); 2],
    pub(in crate::storage::maintenance::legacy::bootstrap) cohort_scope: [u8; 32],
    pub(in crate::storage::maintenance::legacy::bootstrap) administration_selector:
        Option<(PathBuf, Entry)>,
    pub(in crate::storage::maintenance::legacy::bootstrap) enrollment_runs:
        Option<(PathBuf, Entry)>,
}
