mod compare;

use super::super::super::{
    capsule::SOURCE_CAPSULE_STATE_BYTES, disk::STATE_BYTES, source_file::stamp,
};
use std::fs::File;
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
    crate::storage::locks::FixedFileStamp,
};

pub(in crate::storage::maintenance::legacy::guard::observation) struct Stamps {
    pub(super) gate: FixedFileStamp,
    pub(super) state: FixedFileStamp,
}

pub(super) fn read(gate: &File, state: &File) -> Result<Stamps, FixedControlError> {
    let gate_stamp = stamp(gate)?;
    let state_stamp = stamp(state)?;
    if !matches!(state_stamp.len(), STATE_BYTES | SOURCE_CAPSULE_STATE_BYTES) {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(Stamps {
        gate: gate_stamp,
        state: state_stamp,
    })
}
