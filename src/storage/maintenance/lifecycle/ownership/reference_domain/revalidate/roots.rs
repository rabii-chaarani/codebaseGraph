use crate::error::NativeError;
use crate::storage::locks::path_identity;

use super::super::super::directory_identity;
use super::ReferenceDomain;

impl ReferenceDomain {
    pub(in crate::storage::maintenance::lifecycle::ownership::reference_domain::revalidate) fn storage_is_current(
        &self,
    ) -> Result<bool, NativeError> {
        Ok(
            directory_identity(&self.destination_root)? == self.scope.destination
                && path_identity(&self.writer_path)? == self.scope.writer
                && self.reference_root_is_current(0)?
                && self.reference_root_is_current(1)?,
        )
    }

    fn reference_root_is_current(&self, index: usize) -> Result<bool, NativeError> {
        Ok(self.reference_roots[index]
            .as_deref()
            .map(directory_identity)
            .transpose()?
            == self.scope.reference_roots[index])
    }
}
