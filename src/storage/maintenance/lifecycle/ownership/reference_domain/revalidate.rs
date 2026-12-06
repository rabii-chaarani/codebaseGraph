use crate::error::NativeError;

use super::super::optional_resource_identity;
use super::{address, ReferenceDomain};

mod artifacts;
mod roots;

pub(super) use artifacts::artifact_identity;

impl ReferenceDomain {
    pub(crate) fn revalidate(&self) -> Result<bool, NativeError> {
        let current_root = artifact_identity(&self.artifact_root)?;
        let address = self
            .raw_address
            .as_ref()
            .map_or_else(|| address::writer(&self.writer_path), address::direct);
        Ok(address == self.scope.address
            && current_root == self.artifact_identity
            && optional_resource_identity(&self.artifact_root.join(".use.lock"))?
                == self.use_identity
            && self.storage_is_current()?)
    }
}
