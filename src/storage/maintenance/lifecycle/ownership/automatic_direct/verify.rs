mod guards;
mod persisted;

use super::PreparedAutomaticDirect;
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedLockedFile,
    crate::storage::locks::RootedDirectory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

impl PreparedAutomaticDirect {
    /// The caller holds the writer, native family/resource and root-use guards.
    pub(crate) fn verify(
        &mut self,
        destination: &RootedDirectory,
        artifact: &RootedDirectory,
        writer: &FixedLockedFile,
        root_use: &FixedLockedFile,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        grant.check()?;
        self.verify_guards(destination, artifact, writer, root_use)?;
        grant.take_entries(2)?;
        self.verify_persisted(artifact)?;
        grant.check_time()?;
        Ok(())
    }
}
