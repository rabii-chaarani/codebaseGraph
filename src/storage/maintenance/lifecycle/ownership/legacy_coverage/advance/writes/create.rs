use super::set_created_file_nonce;
use super::{sync_control, Error, MutationGrant, PreparedLegacyCoverage, RootedDirectory};
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::parent,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::NAMES,
};

impl PreparedLegacyCoverage {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::advance) fn create_control(
        &self,
        root: &RootedDirectory,
        managed: &RootedDirectory,
        grant: &mut MutationGrant,
    ) -> Result<(), Error> {
        let i = self.ledger.index;
        let parent = parent(i, managed, root);
        grant.take_entry()?;
        grant.check_time()?;
        let file = parent.create_new(NAMES[i])?;
        grant.check_time()?;
        set_created_file_nonce(&file, &self.ledger.operation)?;
        sync_control(&file, parent, grant)
    }
}
