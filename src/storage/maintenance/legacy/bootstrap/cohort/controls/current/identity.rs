use super::super::RootProof;
use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem, FixedFileStamp,
    LockedFile,
};
use crate::storage::maintenance::legacy::bootstrap::raw_coordination;
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;

pub(super) fn matches(
    proof: &RootProof,
    gate: &LockedFile,
    gate_file: &File,
    owner: &File,
) -> Result<bool, FixedControlError> {
    Ok(
        FixedFileStamp::capture(gate_file, Kind::File)?.identity() == proof.binding.gate
            && FixedFileStamp::capture(owner, Kind::File)?.identity() == proof.binding.owner
            && gate.identity().map_err(|_| invalid(Problem::Changed))? == proof.binding.gate
            && raw_coordination(gate_file)? == proof.gate_header
            && raw_coordination(owner)? == proof.owner_header,
    )
}
