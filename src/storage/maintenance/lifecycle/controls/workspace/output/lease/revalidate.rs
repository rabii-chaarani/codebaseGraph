use super::super::super::binding::parent;
use super::{writers, WorkspaceOutputLease};
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;

impl WorkspaceOutputLease {
    pub(in crate::storage::maintenance::lifecycle::controls) fn revalidate(
        &self,
    ) -> Result<(), NativeError> {
        self.binding.check_building()?;
        let parent = self
            .mutation
            .artifact_root_producer_capability()?
            .ok_or_else(invalid_control_io)?;
        if !parent::matches(&self.binding.scope, &parent)
            || !writers::matches(&self.writers, &self.binding.scope)?
        {
            return Err(invalid_control_io().into());
        }
        Ok(())
    }
}
