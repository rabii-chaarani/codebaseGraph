use crate::storage::maintenance::collection::backup::{
    BackupAction, BackupPreparationState, BackupWork, FixedControlError,
};

use crate::storage::maintenance::legacy::stream::association::finish_association_source_step;

pub(crate) fn finish_work(
    work: &mut BackupWork,
    state: &mut BackupPreparationState,
) -> Result<(), FixedControlError> {
    match &mut work.action {
        BackupAction::Association { committed, .. } => {
            if let Some(committed) = committed.take() {
                finish_association_source_step(&mut state.selected, committed)?;
            }
        }
        BackupAction::CleanupSource(work) => drop(work.receipt.take()),
        BackupAction::Create(work) => state.created = work.created.take(),
        _ => {}
    }
    Ok(())
}
