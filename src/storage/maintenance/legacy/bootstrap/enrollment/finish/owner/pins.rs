use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedFileStamp, COORDINATION_HEADER_BYTES,
};
use crate::storage::maintenance::legacy::bootstrap::enrollment::custody::Custody;
use crate::storage::maintenance::legacy::bootstrap::raw_coordination;
use std::fs::File;

pub(super) struct Pins {
    pub(super) state_stamp: FixedFileStamp,
    pub(super) state: File,
    pub(super) gate: File,
    pub(super) gate_header: [u8; COORDINATION_HEADER_BYTES],
    pub(super) owner_header: [u8; COORDINATION_HEADER_BYTES],
    pub(super) root: File,
}

pub(super) fn capture(custody: &Custody) -> Result<Pins, FixedControlError> {
    let state = &custody.state.file;
    let gate = custody.write.gate.file();
    Ok(Pins {
        state_stamp: FixedFileStamp::capture(state, Kind::File)?,
        state: state.try_clone()?,
        gate: gate.try_clone()?,
        gate_header: raw_coordination(gate)?,
        owner_header: raw_coordination(custody.write.owner.file())?,
        root: custody.directories.root.pin_handle()?,
    })
}
