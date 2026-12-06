mod pins;

use super::{boundary::Boundary, LegacySourceOwner, PreparedLegacyScope};
use crate::storage::locks::FixedControlError;

pub(super) fn retain(
    prepared: &PreparedLegacyScope,
    source: Boundary,
) -> Result<LegacySourceOwner, FixedControlError> {
    let pins = pins::capture(&source.custody)?;
    let accepted = source.accepted;
    Ok(LegacySourceOwner {
        state_stamp: pins.state_stamp,
        state_pin: pins.state,
        gate_pin: pins.gate,
        gate_header: pins.gate_header,
        artifact_header: prepared.coordination[2],
        owner_header: pins.owner_header,
        commit: accepted.commit,
        owner: source.custody.write.owner,
        staging: false,
        pending_publication: false,
        _root_pin: pins.root,
        binding: accepted.binding,
        record: accepted.record,
        state_path: prepared.paths.controls[1].clone(),
        gate_path: prepared.paths.controls[0].clone(),
        _floor: source.custody.floor,
    })
}
