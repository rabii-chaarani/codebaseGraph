use super::{ManagedCleanupReport, ManagedJanitorReport};
use crate::error::NativeError;

impl ManagedJanitorReport {
    pub(in crate::storage::managed) fn into_legacy(
        mut self,
    ) -> Result<ManagedCleanupReport, NativeError> {
        match self.first_issue.take() {
            Some(issue) => Err(issue.source),
            None => Ok(self.legacy),
        }
    }
}
