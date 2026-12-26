use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::super::outcome::publisher::Publisher;
use super::super::super::super::outcome::{
    RecoveredMissingWorkspace, RemovedWorkspace, WorkspaceRootOutcome,
};
use super::super::super::super::record::spec::RemovalSpec;

pub(super) fn emit(
    spec: &RemovalSpec,
    removed: Option<&RemovedWorkspace>,
    grant: &mut MutationGrant,
    done: &mut Publisher<'_>,
) -> Result<(), FixedControlError> {
    if let Some(removed) = removed {
        done(&WorkspaceRootOutcome::Removed(removed), grant)?;
    } else {
        let missing = RecoveredMissingWorkspace {
            root: spec.root,
            nonce: spec.nonce,
            source: spec.source_epoch,
        };
        done(&WorkspaceRootOutcome::RecoveredMissing(&missing), grant)?;
    }

    Ok(())
}
