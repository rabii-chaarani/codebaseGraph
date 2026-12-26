use crate::error::NativeError;

use super::super::{directory_identity, invalid};
use super::ArtifactUseLease;

mod bind;
mod record;

impl ArtifactUseLease {
    pub(in crate::storage::maintenance::lifecycle::ownership) fn revalidate(
        &self,
    ) -> Result<(), NativeError> {
        if directory_identity(&self.root)? != self.identity
            || !self
                .lock
                .verifies(&self.root.join(".use.lock"), self.lock.mode())?
        {
            return Err(invalid("artifact_root_incarnation_changed"));
        }
        Ok(())
    }
}
