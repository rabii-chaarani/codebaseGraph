use super::super::invalid;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::{CleanupMemory, ReservedBytes};
use crate::storage::maintenance::legacy::stream::LegacyStreamHeader;
use crate::storage::maintenance::legacy::stream::LegacyStreamReplay;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

/// Hold the validated source prefix's replay reservation across preparation.
pub(super) struct CustodyPrefix<'a> {
    _replay: LegacyStreamReplay<'a>,
}

pub(super) struct NativeCheckpoint<'a> {
    pub(super) bytes: ReservedBytes,
    _prefix: CustodyPrefix<'a>,
}

pub(super) fn committed<'a>(
    metadata: &'a PreparedPrivateMetadata,
    header: LegacyStreamHeader,
    memory: &'a CleanupMemory,
) -> Result<CustodyPrefix<'a>, FixedControlError> {
    let replay = LegacyStreamReplay::from_header(metadata, header, memory)?;
    Ok(CustodyPrefix { _replay: replay })
}

pub(super) fn checkpoint<'a>(
    metadata: &'a PreparedPrivateMetadata,
    header: &LegacyStreamHeader,
    memory: &'a CleanupMemory,
) -> Result<NativeCheckpoint<'a>, FixedControlError> {
    let version = header.source_version().ok_or_else(invalid)?;
    let replay = LegacyStreamReplay::new(metadata, &version, header.context_digest(), memory)?;
    let bytes = replay.checkpoint()?;
    Ok(NativeCheckpoint {
        bytes,
        _prefix: CustodyPrefix { _replay: replay },
    })
}
