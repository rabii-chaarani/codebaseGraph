use super::{PreparedLegacyScope, UseGuards};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::{init_coordination, raw_coordination};
use crate::storage::maintenance_legacy_guard::invalid;

pub(super) fn initialize(
    prepared: &PreparedLegacyScope,
    guards: &UseGuards,
    grant: &mut MutationGrant,
) -> Result<[u8; 32], FixedControlError> {
    let file = guards.root_use.file();
    let header = &prepared.coordination[2];
    if file.metadata()?.len() == 0 {
        init_coordination(file, header, grant)?;
    }
    if raw_coordination(file)? != *header {
        return Err(invalid(Problem::Changed));
    }
    Ok(header[8..40].try_into().unwrap())
}
