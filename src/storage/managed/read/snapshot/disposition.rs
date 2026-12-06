use crate::error::NativeError;
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::disposition::observe_generation_disposition;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::disposition::GenerationDisposition;
use crate::storage::managed::ManagedStore;

impl ManagedStore {
    pub(super) fn check_read_disposition(
        &self,
        generation: &GenerationPaths,
    ) -> Result<(), NativeError> {
        // Only a verified FINAL blocks a committed read. Optional records can
        // be absent or unreadable in an older installation.
        if let Ok(memory) = CleanupMemory::new(64 * 1024) {
            if matches!(
                observe_generation_disposition(self.layout.storage_root(), generation, &memory),
                Ok(GenerationDisposition::Final)
            ) {
                return Err(NativeError::InvalidInput(
                    "managed graph generation was retired; rebuild required".into(),
                ));
            }
        }
        Ok(())
    }
}
