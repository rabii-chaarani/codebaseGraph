use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::generations_engine::{
    invalid, LegacyNativePreparationState, LegacyNativeWork,
};

mod owner;
mod receipt;

/// ACK and disposal are deliberately outside both execution and role permits.
pub(crate) fn finish_work(
    work: &mut LegacyNativeWork,
    state: &mut LegacyNativePreparationState,
) -> Result<(), FixedControlError> {
    receipt::acknowledge(work, state)?;
    let mut job = work.job.take().ok_or_else(invalid)?;
    owner::recover(work, &mut job)?;
    owner::release_when_retiring(work, &mut job, state);
    if work.done {
        state.association.clear();
        drop(job);
    } else {
        state.job = Some(job);
    }
    Ok(())
}
