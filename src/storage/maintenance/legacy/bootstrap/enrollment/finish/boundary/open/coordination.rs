use super::{PreparedLegacyScope, UseGuards};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::guard::invalid;
use {
    crate::storage::maintenance::legacy::bootstrap::init_coordination,
    crate::storage::maintenance::legacy::bootstrap::raw_coordination,
};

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
