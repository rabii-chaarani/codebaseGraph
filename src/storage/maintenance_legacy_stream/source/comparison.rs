use super::{LegacyClosedVersion, StreamSource};
use crate::storage::maintenance_legacy_association::LegacyCheckpoint;

impl StreamSource {
    pub(in crate::storage::maintenance_legacy_stream) fn closed_version(
        &self,
    ) -> Option<LegacyClosedVersion> {
        match self {
            Self::Closed(source) => Some(*source),
            Self::Active(_) => None,
        }
    }

    pub(in crate::storage::maintenance_legacy_stream) fn digest(&self) -> [u8; 32] {
        match self {
            Self::Closed(source) => source.context_digest(),
            Self::Active(source) => source.context_digest(),
        }
    }

    pub(in crate::storage::maintenance_legacy_stream) fn matches(
        &self,
        checkpoint: &LegacyCheckpoint,
    ) -> bool {
        match self {
            Self::Closed(source) => checkpoint.matches_closed_source(
                source.database_stamp(),
                source.manifest_stamp(),
                source.cache_identity(),
            ),
            Self::Active(source) => source.matches_snapshot(checkpoint),
        }
    }
}
