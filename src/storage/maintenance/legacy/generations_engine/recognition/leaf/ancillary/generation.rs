use super::{invalid, FixedControlError, Job};
use crate::storage::managed::{GenerationMetadata, GenerationRetirement};

pub(super) fn verify(job: &Job, bytes: &[u8]) -> Result<(), FixedControlError> {
    let metadata: GenerationMetadata = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    if !matches!(metadata.schema_version, 1 | 2)
        || metadata.generation_id.as_bytes() != &job.member_name[4..usize::from(job.member_len)]
    {
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn verify_retirement(bytes: &[u8]) -> Result<(), FixedControlError> {
    let _: GenerationRetirement = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    Ok(())
}
