use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::{
    protocol::header::record::LegacyStreamHeader,
    replay::{chain::validate_prefix, LegacyStreamReplay},
};

impl<'a> LegacyStreamReplay<'a> {
    pub(crate) fn from_header(
        metadata: &'a PreparedPrivateMetadata,
        original: LegacyStreamHeader,
        memory: &'a CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        let state = original.state;
        if !state.intent.done() || metadata.stream_len() < state.extent.committed.offset {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        validate_prefix(metadata, state.identity.context, state.extent, memory)?;
        Ok(Self {
            metadata,
            state,
            memory,
            _floor: memory
                .reserve(std::mem::size_of::<Self>() + 8192)
                .map_err(FixedControlError::Resource)?,
        })
    }
}
