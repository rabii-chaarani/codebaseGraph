mod origin;
mod recovery;

use super::super::super::{boxed_metadata, MemoryBox};
use super::Role;
use crate::storage::maintenance::lifecycle::admission::{
    PreparedPrivateMetadata, RootOriginBinding,
};

pub(super) struct Slot {
    pub(super) scope: RootOriginBinding,
    pub(super) metadata: MemoryBox<PreparedPrivateMetadata>,
}

impl Role<'_> {
    pub(super) fn metadata(&self) -> Option<Slot> {
        let scope = self.origin().ok()?;
        let metadata = boxed_metadata(self.request.target, &scope, self.request.memory).ok()?;
        Some(Slot { scope, metadata })
    }
}

pub(super) use recovery::box_update;
