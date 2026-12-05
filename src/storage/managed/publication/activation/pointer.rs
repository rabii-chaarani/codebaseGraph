use crate::error::NativeError;
use crate::storage::atomic::{sync_dir, write_json_atomically};
use crate::storage::managed::{generation::ActiveGeneration, ManagedStore};

impl ManagedStore {
    pub(super) fn write_active_pointer(
        &self,
        active: &ActiveGeneration,
    ) -> Result<(), NativeError> {
        #[cfg(test)]
        if crate::storage::managed::faults::has_pointer_rename_fault() {
            return crate::storage::atomic::write_json_atomically_with_fault(
                &self.layout.active_pointer_path(),
                active,
                crate::storage::atomic::AtomicWriteFailure::AfterRename,
            );
        }
        write_json_atomically(&self.layout.active_pointer_path(), active)
    }
    pub(in crate::storage::managed::publication) fn complete_root_sync(
        &self,
    ) -> Result<(), NativeError> {
        #[cfg(test)]
        crate::storage::managed::faults::check_root_sync_fault(self.layout.storage_root())?;
        sync_dir(self.layout.storage_root())
    }
}
