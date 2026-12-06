use super::{Application, FixedControlError, MetadataAction};
use crate::storage::maintenance::legacy::generations_engine::invalid;
use crate::storage::maintenance::lifecycle::admission::with_private_metadata;

pub(super) fn publish(
    app: &mut Application<'_>,
    action: &mut MetadataAction,
) -> Result<(), FixedControlError> {
    if !app.job.owner.as_ref().unwrap().is_current(app.memory)? {
        return Err(invalid());
    }
    let effects = action.update.effects() + usize::from(action.reset.is_some()) * 2;
    with_private_metadata(
        &mut action.metadata,
        app.grant,
        effects,
        &mut |mutation, grant| {
            if let Some(len) = action.reset {
                mutation.reset_stream(len, grant)?;
            }
            mutation.publish_control(&action.update, grant)
        },
    )?;
    Ok(())
}
