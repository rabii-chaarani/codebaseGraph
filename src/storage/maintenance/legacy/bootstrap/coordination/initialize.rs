mod owner;

pub(in crate::storage::maintenance::legacy::bootstrap) use owner::init_owner_coordination;

use crate::storage::locks::{
    FixedControlError, FixedControlProblem as Problem, COORDINATION_HEADER_BYTES,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::write_range,
};

pub(in crate::storage::maintenance::legacy::bootstrap) fn init_coordination(
    file: &File,
    image: &[u8; COORDINATION_HEADER_BYTES],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    if file.metadata()?.len() != 0 {
        return Err(invalid(Problem::InvalidRecord));
    }
    write_range(file, 0, image, grant)
}
