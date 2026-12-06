mod replay;
mod vacant;

use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::stream::protocol::header::wire::read,
    crate::storage::maintenance::legacy::stream::protocol::state::StreamState,
    crate::storage::maintenance::legacy::stream::source::StreamSource,
};
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

pub(in crate::storage::maintenance::legacy::stream::association) struct Observed {
    pub(super) metadata: MemoryBox<PreparedPrivateMetadata>,
    pub(super) scope: RootOriginBinding,
    pub(in crate::storage::maintenance::legacy::stream::association) source: StreamSource,
    pub(super) state: Option<MemoryBox<StreamState>>,
}

pub(super) fn read(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    scope: RootOriginBinding,
    source: StreamSource,
    backup: bool,
    memory: &CleanupMemory,
) -> Result<Observed, FixedControlError> {
    let state = box_state(&metadata, memory)?;
    let source = if let Some(state) = &state {
        source.confirm(&state.identity.source, backup == state.identity.is_backup())?
    } else {
        vacant::check(&metadata, scope)?;
        source
    };
    Ok(Observed {
        metadata,
        scope,
        source,
        state,
    })
}

// Keep the authenticated stream state charged on the heap across source setup.
#[inline(never)]
fn box_state(
    metadata: &PreparedPrivateMetadata,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<StreamState>>, FixedControlError> {
    metadata
        .payload()
        .and_then(|bytes| read::state(bytes).ok())
        .map(|state| MemoryBox::new(state, memory).map_err(FixedControlError::Resource))
        .transpose()
}

impl Observed {
    pub(super) fn context(&self) -> Option<[u8; 32]> {
        self.state.as_ref().map(|state| state.identity.context)
    }
}
