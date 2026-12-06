use super::{FixedControlError, LegacyNativePreparationState, LegacyNativeWork};
use crate::storage::maintenance::legacy::generations_engine::Action;
use crate::storage::maintenance::legacy::stream::finish_association_source_step;

pub(super) fn acknowledge(
    work: &mut LegacyNativeWork,
    state: &mut LegacyNativePreparationState,
) -> Result<(), FixedControlError> {
    if matches!(work.action, Action::Association(_)) {
        if let Some(committed) = work.committed.take() {
            finish_association_source_step(&mut state.association, committed)?;
        }
    } else {
        let _ = work.committed.take();
    }

    Ok(())
}
