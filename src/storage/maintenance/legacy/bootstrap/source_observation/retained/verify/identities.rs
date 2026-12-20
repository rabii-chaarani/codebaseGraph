use super::super::Pins;
use crate::storage::locks::{
    FileIdentity, FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem,
    FixedFileStamp, RootedDirectory,
};
use crate::storage::maintenance::legacy::guard::{invalid, Binding};
use std::fs::File;

pub(super) fn verify(
    binding: &Binding,
    root: &RootedDirectory,
    saved: &Pins,
    gate: &File,
    owner: &File,
) -> Result<(), FixedControlError> {
    if root.identity() != binding.root {
        return Err(invalid(Problem::Changed));
    }
    verify_pair(gate, &saved.gate, binding.gate)?;
    verify_pair(&saved.owner, owner, binding.owner)
}

fn verify_pair(
    first: &File,
    second: &File,
    identity: FileIdentity,
) -> Result<(), FixedControlError> {
    if FixedFileStamp::capture(first, Kind::File)?.identity() != identity
        || FixedFileStamp::capture(second, Kind::File)?.identity() != identity
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
