use super::super::super::LegacySourceOwner;
use crate::storage::locks::{
    FileIdentity, FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem,
    FixedFileStamp, RootedDirectory,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;

pub(super) fn verify(
    owner: &LegacySourceOwner,
    root: &RootedDirectory,
    gate: &File,
    owner_name: &[u8],
) -> Result<File, FixedControlError> {
    let named_owner = root.open_metadata_file(owner_name)?;
    require([
        (&named_owner, owner.binding.owner),
        (&owner.gate_pin, owner.binding.gate),
    ])?;
    if root.identity() != owner.binding.root {
        return Err(invalid(Problem::Changed));
    }
    require([
        (gate, owner.binding.gate),
        (owner.owner.file(), owner.binding.owner),
    ])?;
    Ok(named_owner)
}

fn require(files: [(&File, FileIdentity); 2]) -> Result<(), FixedControlError> {
    for (file, identity) in files {
        if FixedFileStamp::capture(file, Kind::File)?.identity() != identity {
            return Err(invalid(Problem::Changed));
        }
    }
    Ok(())
}
