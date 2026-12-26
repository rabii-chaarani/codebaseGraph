use super::{LegacyIssue, LEGACY_CHECKPOINT_BYTES};
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::legacy::association::fixed;
use crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch;

pub(super) struct Source {
    pub(super) expected: ReferenceEpoch,
    pub(super) database: FixedFileStamp,
    pub(super) manifest: FixedFileStamp,
}

pub(super) fn read(bytes: &[u8; LEGACY_CHECKPOINT_BYTES]) -> Result<Source, LegacyIssue> {
    let expected =
        ReferenceEpoch::decode_checkpoint((&bytes[16..528]).try_into().unwrap()).map_err(fixed)?;
    let database =
        FixedFileStamp::decode_checkpoint((&bytes[528..608]).try_into().unwrap()).map_err(fixed)?;
    let manifest =
        FixedFileStamp::decode_checkpoint((&bytes[608..688]).try_into().unwrap()).map_err(fixed)?;
    Ok(Source {
        expected,
        database,
        manifest,
    })
}
