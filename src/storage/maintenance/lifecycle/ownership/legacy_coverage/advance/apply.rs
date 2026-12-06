use super::{guard, Error, MutationGrant, PreparedLegacyCoverage};
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::Step;
use std::fs::File;

impl PreparedLegacyCoverage {
    pub(super) fn apply_step(
        &self,
        root: &RootedDirectory,
        managed: &RootedDirectory,
        ledger_file: Option<File>,
        grant: &mut MutationGrant,
    ) -> Result<bool, Error> {
        let effect = match self.step {
            Step::Seed => self.write_seed(root, grant),
            Step::Create => self.create_control(root, managed, grant),
            Step::Fill(stamp) => self.fill_control(root, managed, stamp, grant),
            Step::Acknowledge(stamp) => {
                self.acknowledge_control(root, managed, stamp, ledger_file, grant)
            }
            Step::Done(stamp) => return guard::done::verify(root, stamp, grant),
        };
        effect?;
        grant.check_time()?;
        Ok(false)
    }
}
