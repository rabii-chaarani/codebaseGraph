use super::super::payload::header::validated_header;
use super::super::prefix::{self, NativeCheckpoint};
use super::{
    CleanupMemory, FixedControlError, Job, LegacyClosedVersion, LegacyStreamHeader,
    PreparedPrivateMetadata,
};

/// The checkpoint and replay floor are charged through the control update.
pub(super) struct VerifiedCheckpoint<'a> {
    _checkpoint: NativeCheckpoint<'a>,
    pub(super) original: LegacyStreamHeader,
}

pub(super) fn verify<'a>(
    metadata: &'a PreparedPrivateMetadata,
    job: &Job,
    version: LegacyClosedVersion,
    header: &LegacyStreamHeader,
    memory: &'a CleanupMemory,
) -> Result<VerifiedCheckpoint<'a>, FixedControlError> {
    let checkpoint = prefix::checkpoint(metadata, header, memory)?;
    let original = validated_header(checkpoint.bytes.as_slice(), job, version)?;
    Ok(VerifiedCheckpoint {
        _checkpoint: checkpoint,
        original,
    })
}
