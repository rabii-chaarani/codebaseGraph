mod recover;

mod verified;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use crate::storage::maintenance::legacy::stream::replay::LegacyStreamReplay;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

impl<'a> LegacyStreamReplay<'a> {
    pub(crate) fn new(
        metadata: &'a PreparedPrivateMetadata,
        expected: &LegacyClosedVersion,
        context: [u8; 32],
        memory: &'a CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        Self::with_source_digest(
            metadata,
            || expected.context_digest(),
            context,
            false,
            memory,
        )
    }

    pub(in crate::storage::maintenance::legacy::stream) fn with_source_digest(
        metadata: &'a PreparedPrivateMetadata,
        expected: impl FnOnce() -> [u8; 32],
        context: [u8; 32],
        require_backup: bool,
        memory: &'a CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        verified::read(metadata, expected, context, require_backup, memory)
    }
}
