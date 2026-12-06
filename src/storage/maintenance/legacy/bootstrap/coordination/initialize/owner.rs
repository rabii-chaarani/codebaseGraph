use super::{init_coordination, FixedControlError, MutationGrant, COORDINATION_HEADER_BYTES};
#[cfg(windows)]
use crate::storage::locks::set_created_file_nonce;
use std::fs::File;

pub(in crate::storage::maintenance::legacy::bootstrap) fn init_owner_coordination(
    file: &File,
    image: &[u8; COORDINATION_HEADER_BYTES],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    init_coordination(file, image, grant)?;
    #[cfg(windows)]
    {
        grant.take_entries(2)?;
        set_created_file_nonce(file, image[8..40].try_into().unwrap())?;
        grant.check()?;
    }
    Ok(())
}
