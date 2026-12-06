use super::{FixedControlError, Job, LegacyNativePreparationState, Preparation};
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use {
    crate::storage::maintenance::legacy::stream::association::context::AssociationScope,
    crate::storage::maintenance::legacy::stream::association::prepare_association_source,
    crate::storage::maintenance::legacy::stream::association::AssociationRequest,
    crate::storage::maintenance::legacy::stream::association::AssociationSourceProgress,
};

mod handles;

pub(super) fn advance(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    job: &Job,
    version: LegacyClosedVersion,
) -> Result<AssociationSourceProgress, FixedControlError> {
    let request = AssociationRequest {
        target: preparation.target,
        scope: AssociationScope {
            domain: preparation.domain,
            expected: preparation.expected,
            artifact_root_path: job.scope.artifact_root(),
            repository_root: &preparation.target.repository_root,
            owner: job.owner.as_ref(),
            backup: None,
        },
        memory: preparation.memory,
        cancel: preparation.cancel,
    };
    let files = if state.association.needs_source_handles() {
        Some(handles::open(job, version)?)
    } else {
        None
    };
    prepare_association_source(request, files, &mut state.association)
}
