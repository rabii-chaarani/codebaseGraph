use crate::storage::locks::FixedControlProblem as Problem;
mod apply;
mod guard;
mod writes;

use super::{controls::verify_acknowledged, PreparedLegacyCoverage};
use crate::storage::locks::FixedControlError as Error;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::ownership::AdministrativeCoverageAuthority;

impl PreparedLegacyCoverage {
    pub(crate) fn advance(
        &self,
        authority: &impl AdministrativeCoverageAuthority,
        grant: &mut MutationGrant,
    ) -> Result<bool, Error> {
        grant.check()?;
        guard::verify_authority(&self.ledger.binding, authority)?;
        let root = authority.artifact_directory();
        let managed = authority.directory();
        verify_acknowledged(
            &self.ledger.ids[..self.ledger.index],
            self.ledger.operation,
            managed,
            root,
            || grant.take_entry().map_err(Into::into),
        )?;
        let ledger_file = guard::open_ledger(&self.expected, root, grant)?;
        self.apply_step(root, managed, ledger_file, grant)
    }
}
