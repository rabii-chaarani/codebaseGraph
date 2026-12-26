use super::hash_identity;
use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind, FixedControlScratch,
    FixedFileStamp,
};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use sha2::Sha256;
use std::path::Path;

pub(super) fn hash_roots(
    hash: &mut Sha256,
    paths: [&Path; 2],
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let mut scratch = FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(FixedControlError::Resource)?,
    )?;
    for path in paths {
        let file = open_fixed_control(path, Kind::Directory, false, &mut scratch)?;
        let identity = FixedFileStamp::capture(&file, Kind::Directory)?.identity();
        hash_identity(hash, identity);
    }
    Ok(())
}
