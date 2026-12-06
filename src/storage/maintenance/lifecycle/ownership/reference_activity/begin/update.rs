use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::LockedFile;

use super::controls::Guards;
use super::{ReferenceActivity, ReferenceDomain};

mod guard;
mod persist;
mod record;

pub(super) fn advance(
    root: &Path,
    expected: Option<&ReferenceDomain>,
    held_root_use: &LockedFile,
    guards: Guards,
) -> Result<ReferenceActivity, NativeError> {
    let mut epoch = guard::current(root, &guards, held_root_use)?;
    let mismatch = record::domain_mismatch(&epoch, expected)?;
    if !epoch.record.covered {
        return Ok(record::uncovered(guards.activity));
    }
    record::advance(&mut epoch, mismatch)?;
    let _written = persist::write(root, &epoch, &guards)?;
    Ok(record::outcome(guards.activity, &epoch, mismatch))
}
