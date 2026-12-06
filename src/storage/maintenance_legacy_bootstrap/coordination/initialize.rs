mod owner;

pub(in crate::storage::maintenance_legacy_bootstrap) use owner::init_owner_coordination;

use crate::storage::locks::{
    FixedControlError, FixedControlProblem as Problem, COORDINATION_HEADER_BYTES,
};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_guard::{invalid, write_range};
use std::fs::File;

pub(in crate::storage::maintenance_legacy_bootstrap) fn init_coordination(
    file: &File,
    image: &[u8; COORDINATION_HEADER_BYTES],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    if file.metadata()?.len() != 0 {
        return Err(invalid(Problem::InvalidRecord));
    }
    write_range(file, 0, image, grant)
}
