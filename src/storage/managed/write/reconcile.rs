use super::ManagedWriteSession;
use crate::error::NativeError;
use crate::storage::managed::{
    generation::bundle::validate_ready_generation, reports::ManagedReconciliation,
};

impl ManagedWriteSession {
    pub(crate) fn reconcile_typed(&self) -> Result<ManagedReconciliation, NativeError> {
        let writer = self.writer_lease()?;
        self.store.recover_required_with_owned_writer(writer)
    }

    pub(crate) fn check_active_generation(&self, expected: &str) -> Result<(), NativeError> {
        let active = self.store.read_active_with_shared_lock()?;
        if active.as_ref().map(|a| a.generation_id.as_str()) != Some(expected) {
            return Err(NativeError::InvalidInput(format!(
                "managed publish activated {}, but reopened generation was {:?}",
                expected,
                active.map(|a| a.generation_id)
            )));
        }
        validate_ready_generation(&self.store.layout.generation(expected)?)
    }
}
