use super::{set_created_file_nonce, write_fixed_range};
use super::{sync_control, Error, MutationGrant, PreparedLegacyCoverage, RootedDirectory};
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::LEDGER;

impl PreparedLegacyCoverage {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::advance) fn write_seed(
        &self,
        root: &RootedDirectory,
        grant: &mut MutationGrant,
    ) -> Result<(), Error> {
        grant.take_entry()?;
        grant.check_time()?;
        let file = root.create_new(LEDGER)?;
        grant.check_time()?;
        set_created_file_nonce(&file, &self.ledger.operation)?;
        write_fixed_range(&file, 0, &self.next, grant)?;
        sync_control(&file, root, grant)
    }
}
