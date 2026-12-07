use super::super::Problem;
use super::write_fixed_range;
use super::{Error, MutationGrant, PreparedLegacyCoverage, RootedDirectory};
use crate::storage::locks::FixedFileStamp;
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::parent,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::NAMES,
};

impl PreparedLegacyCoverage {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::advance) fn acknowledge_control(
        &self,
        root: &RootedDirectory,
        managed: &RootedDirectory,
        stamp: FixedFileStamp,
        ledger_file: Option<File>,
        grant: &mut MutationGrant,
    ) -> Result<(), Error> {
        let i = self.ledger.index - 1;
        let parent = parent(i, managed, root);
        grant.take_entry()?;
        let file = parent.open_readonly_file(NAMES[i])?;
        stamp.recheck(&file)?;
        drop(file);
        let file = ledger_file.ok_or(Problem::Changed)?;
        grant.check_time()?;
        write_fixed_range(&file, 0, &self.next, grant)?;
        grant.check_time()?;
        file.sync_all()?;
        Ok(())
    }
}
