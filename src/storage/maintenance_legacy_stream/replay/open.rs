mod recover;

mod verified;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::LegacyClosedVersion;
use crate::storage::maintenance_legacy_stream::replay::LegacyStreamReplay;
use crate::storage::maintenance_legacy_stream::source::{ActiveSourceSnapshot, StreamSource};

impl<'a> LegacyStreamReplay<'a> {
    pub(crate) fn new(
        metadata: &'a PreparedPrivateMetadata,
        expected: &LegacyClosedVersion,
        context: [u8; 32],
        memory: &'a CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        verified::read(
            metadata,
            || expected.context_digest(),
            context,
            false,
            memory,
        )
    }

    pub(crate) fn new_active(
        metadata: &'a PreparedPrivateMetadata,
        expected: &ActiveSourceSnapshot,
        context: [u8; 32],
        memory: &'a CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        verified::read(
            metadata,
            || expected.context_digest(),
            context,
            true,
            memory,
        )
    }
}
impl<'a> LegacyStreamReplay<'a> {
    pub(in crate::storage::maintenance_legacy_stream) fn for_source(
        metadata: &'a PreparedPrivateMetadata,
        source: StreamSource,
        context: [u8; 32],
        memory: &'a CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        match source {
            StreamSource::Closed(original) => Self::new(metadata, &original, context, memory),
            StreamSource::Active(original) => {
                Self::new_active(metadata, &original, context, memory)
            }
        }
    }
}
