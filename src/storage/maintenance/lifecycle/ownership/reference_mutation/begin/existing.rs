use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::LockMode;

use super::super::super::{
    absolute, observe_reference_epoch, reference_activity::existing as existing_lock,
    EpochObservation, ReferenceDomain, ReferenceEpoch,
};
use super::{ReferenceActivity, ReferenceMutation};

mod absent;

pub(super) fn begin(
    root: &Path,
    expected: Option<&ReferenceDomain>,
    nonblocking: bool,
    retirement: Option<&ReferenceEpoch>,
) -> Result<Option<ReferenceMutation<'static>>, NativeError> {
    let root = absolute(root)?;
    let mode = retirement.map_or(LockMode::Shared, |_| LockMode::Exclusive);
    let root_use = match existing_lock::lock(&root.join(".use.lock"), mode, nonblocking) {
        Ok(Some(guard)) => guard,
        Ok(None) => return Ok(None),
        Err(error) => return absent::untracked(&root, error).map(Some),
    };
    if let Some(epoch) = retirement {
        if !unchanged(expected, epoch)? {
            return Ok(None);
        }
    }
    let Some(activity) = ReferenceActivity::begin(&root, expected, nonblocking, &root_use)? else {
        return Ok(None);
    };
    Ok(Some(ReferenceMutation {
        _root_use: Some(root_use),
        activity,
        borrowed_root_use: None,
    }))
}

fn unchanged(
    expected: Option<&ReferenceDomain>,
    before: &ReferenceEpoch,
) -> Result<bool, NativeError> {
    let Some(domain) = expected else {
        return Ok(false);
    };
    Ok(
        matches!(observe_reference_epoch(domain)?,EpochObservation::Verified(current) if &current==before),
    )
}
