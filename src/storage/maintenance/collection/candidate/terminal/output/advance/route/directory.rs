mod remove;

use super::{Apply, CandidateReport, FixedControlError, MutationGrant};
use crate::storage::maintenance::collection::candidate::absent;

impl Apply<'_> {
    pub(super) fn directory(
        &mut self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        match self.work.stage {
            0 => self.append(grant),
            1 => {
                self.remove_empty_directory(grant, report)?;
                self.append(grant)
            }
            2 => {
                self.directory_is_gone()?;
                self.append(grant)
            }
            3 => {
                self.directory_is_gone()?;
                self.unlink_receipt(grant, report)
            }
            _ => Err(Self::invalid()),
        }
    }

    fn directory_is_gone(&self) -> Result<(), FixedControlError> {
        match self.parent.open_directory_readonly(self.work.source.name()) {
            Err(error) if absent(&error) => Ok(()),
            _ => Err(Self::invalid()),
        }
    }
}
