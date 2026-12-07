use crate::storage::locks::LockedFile;

use super::{ArtifactUseLease, ReferenceActivity};

mod begin;
mod provenance;

pub(crate) use provenance::ArtifactRootProducerCapability;

/// Scope-bound producer activity. Missing old coverage permits ordinary work
/// only as untracked; it can never authorize canonical artifact collection.
#[derive(Debug)]
pub(crate) struct ReferenceMutation<'a> {
    pub(super) _root_use: Option<LockedFile>,
    pub(super) activity: ReferenceActivity,
    pub(super) borrowed_root_use: Option<&'a ArtifactUseLease>,
}
impl Drop for ReferenceMutation<'_> {
    fn drop(&mut self) {
        // Release activity before releasing use. A destination cannot obtain
        // exclusive use while this producer still holds a live activity guard.
        drop(self.activity.guard.take());
        drop(self._root_use.take());
    }
}
