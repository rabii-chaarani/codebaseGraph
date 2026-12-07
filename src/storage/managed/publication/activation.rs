mod pointer;
mod prepare;

use crate::error::NativeError;
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::managed::{generation::ActiveGeneration, ManagedStore};

impl ManagedStore {
    pub(in crate::storage::managed::publication) fn activate_published_generation_locked(
        &self,
        published: &GenerationPaths,
    ) -> Result<ActiveGeneration, NativeError> {
        let active = prepare::prepare_pointer(published)?;
        self.write_active_pointer(&active)?;
        self.complete_root_sync()?;
        Ok(active)
    }
}
