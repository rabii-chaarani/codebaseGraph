use crate::storage::maintenance::collection::backup::{
    BackupAction, FixedControlError, MutationGrant,
};

use super::super::{cleanup, control, create, transport};
use super::report::Effect;

pub(super) fn advance(
    action: &mut BackupAction,
    grant: &mut MutationGrant,
) -> Result<Effect, FixedControlError> {
    match action {
        BackupAction::PreparationPending => Ok(Effect::BOOKKEEPING),
        BackupAction::Association { step, committed } => step.advance(grant).map(|done| {
            **committed = Some(done);
            Effect::BOOKKEEPING
        }),
        BackupAction::Control {
            metadata,
            update,
            reset_stream,
        } => control::publish(metadata, update, *reset_stream, grant).map(|()| Effect::BOOKKEEPING),
        BackupAction::Create(work) => create::advance(work, grant).map(|()| Effect::CHANGED),
        BackupAction::Restore(work) => transport::advance(work, grant).map(|()| Effect::CHANGED),
        BackupAction::CleanupSource(work) => {
            cleanup::advance(work, grant).map(|()| Effect::RECLAIMED)
        }
    }
}
