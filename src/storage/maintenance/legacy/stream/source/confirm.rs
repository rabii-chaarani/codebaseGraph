use super::StreamSource;
use crate::storage::locks::{FixedControlError, FixedControlProblem};

impl StreamSource {
    pub(in crate::storage::maintenance::legacy::stream) fn confirm(
        mut self,
        recorded: &Self,
        mode_matches: bool,
    ) -> Result<Self, FixedControlError> {
        let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
        if let (Self::Closed(original), Self::Closed(actual)) = (*recorded, self) {
            if !actual.same_job_source(&original) {
                return Err(invalid());
            }
            self = Self::Closed(original);
        }
        if recorded.digest() != self.digest() || !mode_matches {
            return Err(invalid());
        }
        Ok(self)
    }
}
