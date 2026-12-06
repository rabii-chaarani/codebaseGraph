use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::LockedFile;

use super::super::ReferenceDomain;
use super::ReferenceActivity;

mod controls;
mod update;

impl ReferenceActivity {
    pub(in crate::storage::maintenance::lifecycle::ownership) fn begin(
        root: &Path,
        expected: Option<&ReferenceDomain>,
        nonblocking: bool,
        held_root_use: &LockedFile,
    ) -> Result<Option<Self>, NativeError> {
        if !controls::epoch_exists(root)? {
            return Ok(Some(Self::untracked("reference_epoch_missing")));
        }
        let Some(guard) = controls::open(root, nonblocking)? else {
            return Ok(None);
        };
        update::advance(root, expected, held_root_use, guard).map(Some)
    }
}
