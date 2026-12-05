mod reference;

use crate::error::NativeError;
use crate::storage::containment::collect_registry;
use crate::storage::direct::DirectStore;
use crate::storage::layout::root::create_fresh_reference_root;
use crate::storage::locks::WriterLease;
use crate::storage::maintenance_legacy_guard::reactivate_legacy_source;

impl DirectStore {
    pub(in crate::storage::direct) fn prepare_producer(
        &self,
        explicit_rebuild: bool,
    ) -> Result<WriterLease, NativeError> {
        let parent = self
            .layout
            .db_path()
            .parent()
            .ok_or_else(|| NativeError::InvalidInput("direct parent missing".into()))?;
        let fresh = create_fresh_reference_root(parent)?;
        self.layout.ensure_parents()?;
        let writer = self.open_writer_lock()?;
        if explicit_rebuild {
            // Reactivate before the session retains its ordinary shared guards.
            reactivate_legacy_source(self.layout.db_path(), self.layout.manifest_path(), &writer)?;
        }
        let writer = self.retain_producer_guards(writer, fresh.as_ref())?;
        collect_registry(&self.layout.phase_workspace_root()).map_err(NativeError::InvalidInput)?;
        Ok(writer)
    }
}
