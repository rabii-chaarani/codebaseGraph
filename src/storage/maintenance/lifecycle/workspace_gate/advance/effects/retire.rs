use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::outcome::RemovedWorkspace;
use super::super::subject::Subject;

mod children;
mod entry;

pub(super) fn root(
    root: &RootedDirectory,
    subject: &Subject<'_>,
    guards: &mut [Option<FixedLockedFile>; 3],
    left: &mut usize,
    grant: &mut MutationGrant,
) -> Result<Option<RemovedWorkspace>, FixedControlError> {
    if !children::remove(root, subject, guards, left, grant)? {
        return Ok(None);
    }
    if *left < 3 {
        return Ok(None);
    }
    grant.check_time()?;
    subject
        .parent
        .remove_empty_directory(subject.name(), subject.spec.root)?;
    subject.parent.sync_namespace()?;
    *left -= 3;
    Ok(Some(RemovedWorkspace {
        root: subject.spec.root,
        nonce: subject.spec.nonce,
        source: subject.spec.source_epoch,
    }))
}
