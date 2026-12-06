use crate::error::NativeError;
use crate::storage::locks::{path_identity, LockedFile};

use super::super::super::super::{ArtifactUseLease, ReferenceDomain, ReferenceEpochRecord};

pub(super) fn first(
    domain: &ReferenceDomain,
    root_use: &ArtifactUseLease,
    use_incarnation: [u8; 32],
    incarnation: [u8; 32],
    activity: &LockedFile,
    serial: &LockedFile,
) -> Result<ReferenceEpochRecord, NativeError> {
    Ok(ReferenceEpochRecord {
        version: 2,
        root: root_use.identity,
        use_lock: root_use.lock.identity()?,
        use_incarnation,
        cohort: path_identity(&domain.artifact_root.join(".use-cohort.json"))?,
        scope: domain.scope.clone(),
        incarnation,
        activity: activity.identity()?,
        serial: serial.identity()?,
        counter: 0,
        covered: true,
    })
}
