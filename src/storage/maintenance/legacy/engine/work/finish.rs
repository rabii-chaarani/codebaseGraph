use crate::storage::maintenance::legacy::engine::{
    Action, CleanupMemory, EnrollmentWork, FixedControlError, LegacyPreparationState, LegacyWork,
};

/// Called only after the execution permit and claimed request pins are released.
pub(crate) fn finish_work(
    work: &mut LegacyWork,
    state: &mut LegacyPreparationState,
) -> Result<(), FixedControlError> {
    match &mut work.action {
        Action::Native(native) => {
            crate::storage::maintenance::legacy::generations_engine::finish_work(
                native,
                &mut state.native,
            )
        }
        Action::Pending => Ok(()),
        Action::Staging(work) => work.finish(state),
        Action::Enrollment(prepared) => enrollment(prepared, state, &work.memory),
        Action::Administration(prepared) => {
            enrollment(&mut prepared.enrollment, state, &work.memory)
        }
    }
}

fn enrollment(
    prepared: &mut EnrollmentWork,
    state: &mut LegacyPreparationState,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if prepared.owner.is_some() || prepared.scope.has_accepted_job(memory)? {
        state.interest = false;
        prepared.needs_confirmation = false;
    }
    drop(prepared.owner.take());
    Ok(())
}
