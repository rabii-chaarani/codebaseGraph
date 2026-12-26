use crate::storage::locks::FileIdentity;

mod decode;
mod encode;
mod removing;

#[derive(Clone, Copy, PartialEq, Eq)]
// This Copy control image has a fixed accounted layout; boxing would add allocation and change the verified admission handoff.
#[allow(clippy::large_enum_variant)]
pub(in crate::storage::maintenance::lifecycle::generation_gate) enum GateState {
    Idle,
    Removing {
        generation: [u8; 128],
        len: u8,
        directory: FileIdentity,
        origin: FileIdentity,
        final_record: FileIdentity,
        proof_digest: [u8; 32],
    },
}

pub(in crate::storage) fn legacy_bootstrap_idle_image() -> [u8; 256] {
    GateState::Idle.encode()
}
