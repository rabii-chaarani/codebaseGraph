use crate::storage::maintenance::legacy::association::{LegacyAssociationPreparation, LegacyIssue};

use super::super::start::directories::paths;
use crate::storage::locks::FixedControlScratch;

pub(super) fn require_current(
    job: &LegacyAssociationPreparation,
    scratch: &mut FixedControlScratch,
) -> Result<(), LegacyIssue> {
    for (path, expected) in [
        (&job.artifact_root_path, job.artifact_root.identity()),
        (&job.repository, job.repository_identity),
    ] {
        let (_directory, identity) = paths::open(path, scratch)?;
        if identity != expected {
            return Err(LegacyIssue::Changed);
        }
    }
    Ok(())
}
