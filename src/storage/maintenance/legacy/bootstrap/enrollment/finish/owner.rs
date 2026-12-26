use crate::storage::maintenance::legacy::bootstrap::pins;

use super::{boundary::Boundary, LegacySourceOwner, PreparedLegacyScope};
use crate::storage::locks::FixedControlError;

pub(super) fn retain(
    prepared: &PreparedLegacyScope,
    source: Boundary,
) -> Result<LegacySourceOwner, FixedControlError> {
    let custody = &source.custody;
    let pins = pins::capture(
        &custody.state.file,
        custody.write.gate.file(),
        custody.write.owner.file(),
        &custody.directories.root,
    )?;
    Ok(LegacySourceOwner {
        state_stamp: pins.state_stamp,
        state_pin: pins.state,
        gate_pin: pins.gate,
        gate_header: pins.gate_header,
        artifact_header: prepared.coordination[2],
        owner_header: pins.owner_header,
        commit: source.accepted.commit,
        owner: source.custody.write.owner,
        staging: false,
        pending_publication: false,
        _root_pin: pins.root,
        binding: source.accepted.binding,
        record: source.accepted.record,
        state_path: prepared.paths.controls[1].clone(),
        gate_path: prepared.paths.controls[0].clone(),
        _floor: source.custody.floor,
    })
}
