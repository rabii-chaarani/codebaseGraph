use super::OpenOwner;
use crate::storage::locks::{FixedControlError, COORDINATION_HEADER_BYTES};
use crate::storage::maintenance::legacy::bootstrap::raw_coordination;
use crate::storage::maintenance::legacy::guard::Binding;
use std::fs::File;

pub(super) struct OwnerPins {
    pub(super) state: File,
    pub(super) gate: File,
    pub(super) gate_header: [u8; COORDINATION_HEADER_BYTES],
    pub(super) artifact_header: [u8; COORDINATION_HEADER_BYTES],
    pub(super) owner_header: [u8; COORDINATION_HEADER_BYTES],
    pub(super) root: File,
}

pub(super) fn capture(
    opened: &OpenOwner,
    binding: &Binding,
    staging: bool,
) -> Result<OwnerPins, FixedControlError> {
    let state = opened.state.try_clone()?;
    let gate = opened.gate.file().try_clone()?;
    let gate_header = raw_coordination(opened.gate.file())?;
    let artifact_header = if staging {
        [0; COORDINATION_HEADER_BYTES]
    } else {
        let path = &binding.cache[..binding.cache_len];
        let artifact = opened.root.open_directory_readonly(path)?;
        raw_coordination(&artifact.open_readonly_file(b".use.lock")?)?
    };
    let owner_header = raw_coordination(opened.owner.file())?;
    let root = opened.root.pin_handle()?;
    Ok(OwnerPins {
        state,
        gate,
        gate_header,
        artifact_header,
        owner_header,
        root,
    })
}
