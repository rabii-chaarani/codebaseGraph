use super::WorkspaceRegistration;
use crate::error::NativeError;
use crate::storage::locks::{file_identity, RootedDirectory};
use {
    crate::storage::maintenance::lifecycle::controls::read_exact_image,
    crate::storage::maintenance::lifecycle::controls::WORKSPACE_SCOPE_NAME,
};

mod namespace;

impl WorkspaceRegistration {
    pub(in crate::storage::maintenance::lifecycle::controls) fn revalidate(
        &self,
    ) -> Result<bool, NativeError> {
        let directory =
            RootedDirectory::open_readonly_root(&self.startup.root, self.startup.scope.root)?;
        let file = directory.open_readonly_file(WORKSPACE_SCOPE_NAME)?;
        Ok(file_identity(&file)? == self.startup.scope_file
            && read_exact_image::<512>(&file)? == self.startup.scope.encode()
            && namespace::matches(&directory, &self.startup.scope)?)
    }
}
