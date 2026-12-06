use super::{pins::Pins, Accepted, LegacySourceOwner, PreparedLegacyStagingScope};
use crate::storage::locks::FixedLockedFile;
use crate::storage::maintenance::collection::budget::MemoryReservation;

pub(super) fn retain(
    prepared: &PreparedLegacyStagingScope,
    lease: FixedLockedFile,
    floor: MemoryReservation,
    accepted: Accepted,
    pins: Pins,
) -> LegacySourceOwner {
    LegacySourceOwner {
        state_stamp: pins.state_stamp,
        state_pin: pins.state_pin,
        gate_pin: pins.gate_pin,
        gate_header: pins.gate_header,
        artifact_header: prepared.coordination[2],
        owner_header: pins.owner_header,
        commit: accepted.commit,
        owner: lease,
        staging: true,
        pending_publication: false,
        _root_pin: pins.root,
        binding: accepted.binding,
        record: accepted.record,
        state_path: prepared.paths[1].clone(),
        gate_path: prepared.paths[0].clone(),
        _floor: floor,
    }
}
