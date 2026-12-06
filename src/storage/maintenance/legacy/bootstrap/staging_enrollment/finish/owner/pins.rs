use super::Custody;
use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedFileStamp, COORDINATION_HEADER_BYTES,
};
use crate::storage::maintenance::legacy::bootstrap::raw_coordination;
use std::fs::File;

pub(super) struct Pins {
    pub(super) state_stamp: FixedFileStamp,
    pub(super) state_pin: File,
    pub(super) gate_pin: File,
    pub(super) gate_header: [u8; COORDINATION_HEADER_BYTES],
    pub(super) owner_header: [u8; COORDINATION_HEADER_BYTES],
    pub(super) root: File,
}

pub(super) fn capture(custody: &Custody) -> Result<Pins, FixedControlError> {
    Ok(Pins {
        state_stamp: FixedFileStamp::capture(&custody.state, Kind::File)?,
        state_pin: custody.state.try_clone()?,
        gate_pin: custody.gate.file().try_clone()?,
        gate_header: raw_coordination(custody.gate.file())?,
        owner_header: raw_coordination(custody.owner.file())?,
        root: custody.roots.root.pin_handle()?,
    })
}
