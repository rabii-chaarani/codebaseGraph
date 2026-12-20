use super::super::Pins;
use crate::storage::locks;
use crate::storage::maintenance::legacy::guard::{invalid, Binding};
use std::fs::File;

pub(super) fn verify(
    binding: &Binding,
    root: &locks::RootedDirectory,
    saved: &Pins,
    gate: &File,
    owner: &File,
) -> Result<(), locks::FixedControlError> {
    if root.identity() != binding.root {
        return Err(invalid(locks::FixedControlProblem::Changed));
    }
    verify_pair(gate, &saved.gate, binding.gate)?;
    verify_pair(&saved.owner, owner, binding.owner)
}

fn verify_pair(
    first: &File,
    second: &File,
    identity: locks::FileIdentity,
) -> Result<(), locks::FixedControlError> {
    if locks::FixedFileStamp::capture(first, locks::FixedControlKind::File)?.identity() != identity
        || locks::FixedFileStamp::capture(second, locks::FixedControlKind::File)?.identity()
            != identity
    {
        return Err(invalid(locks::FixedControlProblem::Changed));
    }
    Ok(())
}
