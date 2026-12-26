use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::generations_engine::{control::Control, invalid, Job};
use crate::storage::maintenance::legacy::guard::LegacyPhase;
use crate::storage::maintenance::legacy::stream::protocol::LegacyStreamHeader;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

mod binding;
mod cursor;

pub(super) struct Verified {
    pub(super) control: Control,
    pub(super) phase: LegacyPhase,
    pub(super) original: Option<LegacyStreamHeader>,
}

pub(super) fn verified(
    metadata: &PreparedPrivateMetadata,
    job: &Job,
    memory: &CleanupMemory,
) -> Result<Verified, FixedControlError> {
    let control = Control::decode(metadata.payload().ok_or_else(invalid)?)?;
    let version = job.closed_version();
    binding::verify(&control, job, version)?;
    let phase = version.phase();
    let already_reset =
        control.is_reset() && phase == LegacyPhase::Removed && metadata.stream_len() == 0;
    let original = cursor::original(metadata, &control, job, already_reset, memory)?;
    Ok(Verified {
        control,
        phase,
        original,
    })
}
