mod prefix;
mod verified;

use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::CleanupMemory,
        legacy::stream::protocol::frame::{
            geometry::FRAME_PREFIX, record::LegacyStreamFrame, storage::reserve,
        },
        lifecycle::admission::PreparedPrivateMetadata,
    },
};

impl LegacyStreamFrame {
    pub(in crate::storage::maintenance::legacy::stream) fn read(
        metadata: &PreparedPrivateMetadata,
        offset: u64,
        end: u64,
        memory: &CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        let _floor = memory.reserve(256).map_err(FixedControlError::Resource)?;
        let mut prefix = [0; FRAME_PREFIX];
        metadata.read_stream_exact(offset, &mut prefix)?;
        let len = prefix::length(&prefix, offset, end)?;
        let mut bytes = reserve(memory, len, std::mem::size_of::<Self>())?;
        metadata.read_stream_exact(offset, bytes.as_mut_slice())?;
        let (payload, link) = verified::facts(bytes.as_slice(), &prefix)?;
        let kind = payload.kind;
        Ok(Self { bytes, kind, link })
    }
}
