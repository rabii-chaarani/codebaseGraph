mod encode;

use super::super::super::{invalid, AdmissionError, CleanupMemory, Problem};
use super::super::PreparedPrivateMetadata;
use super::{image, PreparedControlUpdate};
use crate::storage::maintenance::lifecycle::controls::RecoveryStep;

pub(crate) fn prepare_metadata_recovery(
    prepared: &PreparedPrivateMetadata,
    memory: &CleanupMemory,
) -> Result<Option<PreparedControlUpdate>, AdmissionError> {
    let (intent, effects) = match prepared.recovery {
        RecoveryStep::Committed(_) => return Ok(None),
        RecoveryStep::RewriteIntendedSlot(intent) => (intent, 4),
        RecoveryStep::CommitIntendedSlot(intent) => (intent, 2),
        RecoveryStep::Unknown => return Err(invalid(Problem::InvalidRecord)),
    };
    let mut images = image::reserve(memory)?;
    let next = encode::recover(images.as_mut_slice(), prepared, intent)?;
    Ok(Some(PreparedControlUpdate {
        incarnation: prepared.origin.incarnation,
        before: prepared.committed,
        next,
        images,
        effects,
        recovery: true,
    }))
}
