use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::LockMode;

use super::super::super::{
    absolute, reference_activity::existing as existing_lock, ReferenceDomain,
};
use super::{ReferenceActivity, ReferenceMutation};

mod absent;

pub(super) fn begin(
    root: &Path,
    expected: Option<&ReferenceDomain>,
    nonblocking: bool,
) -> Result<Option<ReferenceMutation<'static>>, NativeError> {
    let root = absolute(root)?;
    let root_use = match existing_lock::lock(&root.join(".use.lock"), LockMode::Shared, nonblocking)
    {
        Ok(Some(guard)) => guard,
        Ok(None) => return Ok(None),
        Err(error) => return absent::untracked(&root, error).map(Some),
    };
    let Some(activity) = ReferenceActivity::begin(&root, expected, nonblocking, &root_use)? else {
        return Ok(None);
    };
    Ok(Some(ReferenceMutation {
        _root_use: Some(root_use),
        activity,
        borrowed_root_use: None,
    }))
}
