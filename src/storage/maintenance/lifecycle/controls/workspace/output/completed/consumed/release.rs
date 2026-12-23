use super::super::super::origin::{create_workspace_origin, WorkspaceOriginFile};
use super::*;
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;
impl JsonInput {
    pub(in crate::storage::maintenance::lifecycle) fn retire_verified(
        &self,
        owner: &StagingParent,
        confirmed: impl FnOnce(
            &mut WorkspaceOriginFile<'_>,
            WorkspaceOutputBinding,
            u64,
            [u8; 32],
        ) -> Result<bool, NativeError>,
    ) -> Result<(), NativeError> {
        if !self.name().ends_with(b".json") {
            return Ok(());
        }
        let startup = owner.run.registration().startup_binding();
        let name = std::str::from_utf8(self.name()).map_err(|_| invalid_control_io())?;
        let path = startup.root.join("staging").join(name);
        let Some(dest) = self.destination(owner, &path)? else {
            return Ok(());
        };
        self.verify_file(&owner.staging)?;
        let mut receipt = create_workspace_origin(&dest.scope, self.binding, false)?;
        if confirmed(&mut receipt, self.binding, self.len, self.digest)? {
            dest.scope.revalidate()?;
            owner
                .staging
                .unlink_file(self.name(), self.binding.output)?;
        }
        Ok(())
    }
}
