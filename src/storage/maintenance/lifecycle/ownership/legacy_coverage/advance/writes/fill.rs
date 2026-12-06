use super::write_fixed_range;
use super::{sync_control, Error, MutationGrant, PreparedLegacyCoverage, RootedDirectory};
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::controls::verify_birth;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::parent,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::NAMES,
};

impl PreparedLegacyCoverage {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::advance) fn fill_control(
        &self,
        root: &RootedDirectory,
        managed: &RootedDirectory,
        stamp: FixedFileStamp,
        grant: &mut MutationGrant,
    ) -> Result<(), Error> {
        let i = self.ledger.index;
        let parent = parent(i, managed, root);
        grant.take_entry()?;
        let file = parent.open_existing(NAMES[i])?;
        stamp.recheck(&file)?;
        verify_birth(&file, self.ledger.operation)?;
        grant.check_time()?;
        write_fixed_range(&file, 0, &self.image.as_slice()[..self.len], grant)?;
        sync_control(&file, parent, grant)
    }
}
