use super::{
    invalid, CleanupMemory, Control, FixedControlError, Job, LegacyStreamHeader,
    PreparedPrivateMetadata,
};
use crate::storage::maintenance::legacy::generations_engine::custody;
use crate::storage::maintenance::MaintenanceCursor;

pub(super) fn original(
    metadata: &PreparedPrivateMetadata,
    control: &Control,
    job: &Job,
    already_reset: bool,
    memory: &CleanupMemory,
) -> Result<Option<LegacyStreamHeader>, FixedControlError> {
    let installation = metadata.origin_scope().incarnation;
    let original = if already_reset {
        None
    } else {
        let original = custody::read_custody(metadata, control, job, memory)?;
        if custody::completed_cursor(job, &original, installation)? != control.cursor {
            return Err(invalid());
        }
        Some(original)
    };
    MaintenanceCursor::decode(&control.cursor, installation).map_err(|_| invalid())?;
    Ok(original)
}
