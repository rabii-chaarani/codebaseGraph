use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem, FixedFileStamp,
    RootedDirectory,
};
use crate::storage::maintenance::legacy::guard::{invalid, Binding};
use std::fs::File;

pub(super) fn verify(
    binding: &Binding,
    root: &RootedDirectory,
    state: &File,
    gate: &File,
    owner: &File,
) -> Result<(), FixedControlError> {
    if binding.root != root.identity()
        || binding.gate != FixedFileStamp::capture(gate, Kind::File)?.identity()
        || binding.owner != FixedFileStamp::capture(owner, Kind::File)?.identity()
        || binding.state != FixedFileStamp::capture(state, Kind::File)?.identity()
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
