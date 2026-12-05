mod scan;

use super::RootedDirectory;
use crate::storage::{locks::FixedControlError, maintenance_budget::MutationGrant};

impl RootedDirectory {
    pub(crate) fn contains_only(
        &self,
        allowed: Option<&[u8]>,
        bytes: &mut [u8; 4096],
        grant: &mut MutationGrant,
    ) -> Result<bool, FixedControlError> {
        let mut state = scan::ScopeScan::Empty;
        let result = self.visit_entries(bytes, &mut |name| state.visit(allowed, name, grant));
        state.finish(result)
    }
}
