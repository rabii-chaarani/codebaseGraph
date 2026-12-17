use super::*;
impl CoordinatorClient {
    pub(super) fn initialize_storage(&self) -> Result<(), ApiError> {
        if let Some(layout) = &self.inner.control.managed_initialization {
            // Only the actual mutating acquisition may create this root.
            // Existing roots are never enrolled by observation or emptiness.
            crate::storage::maintenance::lifecycle::ownership::initialize_fresh_managed_domain(
                layout,
            )
            .map_err(|error| {
                ApiError::new("coordinator_unavailable", error.to_string()).retryable(true)
            })?;
        }
        if let Some(layout) = &self.inner.control.direct_initialization {
            crate::storage::maintenance::lifecycle::ownership::initialize_fresh_direct_domain(
                layout,
            )
            .map_err(|error| {
                ApiError::new("coordinator_unavailable", error.to_string()).retryable(true)
            })?;
        }
        Ok(())
    }
}
