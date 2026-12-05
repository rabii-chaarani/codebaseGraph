mod match_source;
mod replay;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::{PreparedPrivateMetadata, RootOriginBinding};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_legacy_stream::{
    protocol::header::record::LegacyStreamHeader, source::StreamSource,
};

pub(in crate::storage::maintenance_legacy_stream::association) struct Observed {
    pub(super) metadata: MemoryBox<PreparedPrivateMetadata>,
    pub(super) scope: RootOriginBinding,
    pub(super) source: StreamSource,
    pub(super) header: Option<MemoryBox<LegacyStreamHeader>>,
}

pub(super) fn read(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    scope: RootOriginBinding,
    source: StreamSource,
    backup: bool,
    memory: &CleanupMemory,
) -> Result<Observed, FixedControlError> {
    let header = box_header(&metadata, memory)?;
    let source = match_source::current(&metadata, &scope, source, header.as_deref(), backup)?;
    Ok(Observed {
        metadata,
        scope,
        source,
        header,
    })
}

// Keep the authenticated cursor image charged on the heap across source setup.
#[inline(never)]
fn box_header(
    metadata: &PreparedPrivateMetadata,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<LegacyStreamHeader>>, FixedControlError> {
    metadata
        .payload()
        .and_then(|bytes| LegacyStreamHeader::decode(bytes).ok())
        .map(|header| MemoryBox::new(header, memory).map_err(FixedControlError::Resource))
        .transpose()
}

impl Observed {
    pub(super) fn context(&self) -> Option<[u8; 32]> {
        self.header.as_ref().map(|header| header.identity.context)
    }
}
