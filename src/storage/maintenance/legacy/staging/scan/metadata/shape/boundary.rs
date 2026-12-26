use super::super::StagingIssue;
use super::Shape;

impl Shape {
    pub(in crate::storage::maintenance::legacy::staging::scan::metadata) fn enter(
        &mut self,
    ) -> Result<(), StagingIssue> {
        self.noncanonical_value()?;
        if self.depth == self.prior.len() {
            return Err(StagingIssue::Unknown);
        }
        self.prior[self.depth] = None;
        self.depth += 1;
        Ok(())
    }

    pub(in crate::storage::maintenance::legacy::staging::scan::metadata) fn leave(
        &mut self,
    ) -> Result<(), StagingIssue> {
        self.noncanonical_value()?;
        self.depth -= 1;
        Ok(())
    }

    pub(in crate::storage::maintenance::legacy::staging::scan::metadata) fn noncanonical_value(
        &self,
    ) -> Result<(), StagingIssue> {
        if self.pending {
            Err(StagingIssue::Unknown)
        } else {
            Ok(())
        }
    }
}
