use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::lifecycle::controls::INTENT_BYTES;

use crate::storage::maintenance::lifecycle::generation_gate::gate::binding::GateBinding;
use crate::storage::maintenance::lifecycle::generation_gate::gate::state::GateState;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::format::FINAL_BYTES;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::format::ORIGIN_BYTES;

mod access;
mod prepare;
mod transport;

#[derive(Clone, Copy)]
pub(super) struct TransportStep {
    pub(super) file: u8,
    pub(super) offset: u64,
    pub(super) len: usize,
    pub(super) bytes: [u8; INTENT_BYTES],
}
pub(crate) struct RemovalScratch {
    pub(super) binding: GateBinding,
    pub(super) gate_header: [u8; 72],
    pub(super) source: [FixedFileStamp; 4],
    pub(super) initial: GateState,
    pub(super) removing: GateState,
    pub(super) origin_image: [u8; ORIGIN_BYTES],
    pub(super) final_image: [u8; FINAL_BYTES],
    pub(super) resource: [u8; 83],
    pub(super) manifest: [u8; 83],
    pub(super) steps: [TransportStep; 8],
    pub(super) count: usize,
    pub(super) position: usize,
    pub(super) recovery_end: usize,
    pub(super) close_end: usize,
    pub(super) readback: [u8; INTENT_BYTES],
    pub(super) names: [u8; 4096],
    #[cfg(test)]
    pub(super) fail_after: Option<usize>,
}
