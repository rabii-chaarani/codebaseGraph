use super::Problem;
pub(super) mod birth;

use crate::storage::locks::{
    file_identity, FileIdentity, FixedControlError as Error, RootedDirectory,
};
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::errors::native;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::parent,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::NAMES,
};

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) fn verify_acknowledged(
    identities: &[FileIdentity],
    operation: [u8; 32],
    managed: &RootedDirectory,
    artifact: &RootedDirectory,
    mut before_entry: impl FnMut() -> Result<(), Error>,
) -> Result<(), Error> {
    for (index, (name, identity)) in NAMES.iter().zip(identities).enumerate() {
        before_entry()?;
        let file = parent(index, managed, artifact).open_readonly_file(name)?;
        if file_identity(&file).map_err(native)? != *identity {
            return Err(Problem::Changed.into());
        }
        birth::verify_birth(&file, operation)?;
    }
    Ok(())
}
