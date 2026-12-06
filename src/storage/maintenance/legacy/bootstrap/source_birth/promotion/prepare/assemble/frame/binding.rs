use super::{Binding, Capture, FixedControlError};
use crate::storage::locks::{
    read_coordination_incarnation, FixedControlKind as Kind, FixedControlProblem as Problem,
    FixedFileStamp,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;

pub(super) fn read(capture: &Capture, mut binding: Binding) -> Result<Binding, FixedControlError> {
    binding.gate = FixedFileStamp::capture(&capture.gate, Kind::File)?.identity();
    binding.owner = FixedFileStamp::capture(&capture.owner, Kind::File)?.identity();
    binding.state = FixedFileStamp::capture(&capture.state, Kind::File)?.identity();
    binding.nonce = required_nonce(&capture.gate)?;
    binding.owner_nonce = required_nonce(&capture.owner)?;
    Ok(binding)
}

fn required_nonce(file: &File) -> Result<[u8; 32], FixedControlError> {
    read_coordination_incarnation(file)
        .map_err(|_| invalid(Problem::Changed))?
        .ok_or_else(|| invalid(Problem::Changed))
}
