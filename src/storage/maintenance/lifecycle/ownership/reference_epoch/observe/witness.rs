use crate::error::NativeError;
use crate::storage::locks::LockedFile;

use super::super::super::{ReferenceDomain, ReferenceEpoch};
use super::super::epoch_root_matches;

pub(super) fn current(
    domain: &ReferenceDomain,
    epoch: &ReferenceEpoch,
    activity: &LockedFile,
    held: Option<&LockedFile>,
) -> Result<bool, NativeError> {
    Ok(activity.is_current()?
        && domain.revalidate()?
        && epoch_root_matches(&domain.artifact_root, &epoch.record, held)?
        && epoch.record.scope == domain.scope
        && epoch.record.covered)
}
