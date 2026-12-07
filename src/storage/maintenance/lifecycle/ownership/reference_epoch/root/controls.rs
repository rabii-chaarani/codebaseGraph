use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::path_identity;

use super::super::super::{
    directory_identity, reject_file_alias, ReferenceEpochRecord, REFERENCE_ACTIVITY_FILE,
    REFERENCE_SERIAL_FILE,
};

mod incarnation;

pub(super) use incarnation::use_incarnation;

pub(super) fn reject_aliases(root: &Path) -> Result<(), NativeError> {
    [
        ".use.lock",
        ".use-cohort.json",
        REFERENCE_ACTIVITY_FILE,
        REFERENCE_SERIAL_FILE,
    ]
    .into_iter()
    .try_for_each(|name| reject_file_alias(&root.join(name)))
}

pub(super) fn matches(root: &Path, record: &ReferenceEpochRecord) -> Result<bool, NativeError> {
    Ok(record.root == directory_identity(root)?
        && record.use_lock == path_identity(&root.join(".use.lock"))?
        && record.activity == path_identity(&root.join(REFERENCE_ACTIVITY_FILE))?
        && record.serial == path_identity(&root.join(REFERENCE_SERIAL_FILE))?)
}
