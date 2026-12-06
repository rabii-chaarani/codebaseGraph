use super::{invalid, FixedControlError, LegacyNativePreparationState, LegacyNativeWork};
use crate::storage::maintenance::legacy::bootstrap::{
    observe_legacy_source_version, reopen_legacy_source_owner,
};
use crate::storage::maintenance::legacy::generations_engine::{Action, Job};
use crate::storage::maintenance::legacy::guard::LegacyPhase;

pub(super) fn recover(work: &LegacyNativeWork, job: &mut Job) -> Result<(), FixedControlError> {
    if matches!(work.action, Action::Recover) && job.owner.is_none() {
        let version =
            observe_legacy_source_version(&mut job.scope, &work.memory)?.ok_or_else(invalid)?;
        job.owner = Some(reopen_legacy_source_owner(
            &mut job.scope,
            &version,
            &work.memory,
        )?);
    }

    Ok(())
}

pub(super) fn release_when_retiring(
    work: &LegacyNativeWork,
    job: &mut Job,
    state: &mut LegacyNativePreparationState,
) {
    if matches!(work.action, Action::Retire)
        || (matches!(work.action, Action::Recover)
            && job.owner.as_ref().is_some_and(|owner| {
                matches!(
                    owner.closed_version().phase(),
                    LegacyPhase::Retiring | LegacyPhase::Removed
                )
            }))
    {
        drop(job.proof.take());
        state.association.clear();
    }
}
