use super::super::super::addresses::STATE;
use std::{fs::File, io::ErrorKind, path::Path};
use {
    crate::storage::locks::path_identity, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlProblem, crate::storage::locks::FixedControlScratch,
    crate::storage::locks::RootedDirectory,
};

pub(super) fn open(
    parent: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<Option<(RootedDirectory, File)>, FixedControlError> {
    let identity = path_identity(parent)
        .map_err(|_| FixedControlError::Invalid(FixedControlProblem::Changed))?;
    let root = RootedDirectory::open_fixed(parent, identity, true, scratch)?;
    let file = match root.open_existing(STATE) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    Ok(Some((root, file)))
}
