mod expected;
mod pins;

use super::{open::OpenOwner, LegacyClosedVersion, LegacySourceOwner};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryReservation;
use crate::storage::maintenance::legacy::guard::Observation;
use std::path::PathBuf;

pub(super) fn owner(
    opened: OpenOwner,
    observed: Observation,
    paths: &[PathBuf; 3],
    version: &LegacyClosedVersion,
    staging: bool,
    floor: MemoryReservation,
) -> Result<LegacySourceOwner, FixedControlError> {
    let pins = pins::capture(&opened, &observed.binding, staging)?;
    let owner = LegacySourceOwner {
        state_stamp: observed.state_stamp,
        state_pin: pins.state,
        gate_pin: pins.gate,
        gate_header: pins.gate_header,
        artifact_header: pins.artifact_header,
        owner_header: pins.owner_header,
        commit: observed.commit,
        owner: opened.owner,
        staging,
        pending_publication: observed.pending,
        _root_pin: pins.root,
        binding: observed.binding,
        record: observed.record,
        state_path: paths[1].clone(),
        gate_path: paths[0].clone(),
        _floor: floor,
    };
    expected::verify(&owner, version)?;
    Ok(owner)
}
