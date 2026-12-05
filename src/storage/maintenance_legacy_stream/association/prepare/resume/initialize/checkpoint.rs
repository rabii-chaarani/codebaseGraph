use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::{CleanupMemory, ReservedBytes};
use crate::storage::maintenance_legacy_stream::association::prepare::observed::Observed;
use crate::storage::maintenance_legacy_stream::replay::LegacyStreamReplay;

pub(super) fn read(
    metadata: &PreparedPrivateMetadata,
    observed: &Observed,
    memory: &CleanupMemory,
) -> Result<Option<ReservedBytes>, FixedControlError> {
    let Some(header) = observed.header.as_ref() else {
        return Ok(None);
    };
    let replay =
        LegacyStreamReplay::for_source(metadata, observed.source, header.identity.context, memory)?;
    Ok(replay.checkpoint().ok())
}
