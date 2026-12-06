use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::controls::SLOT_BYTES;

use super::super::super::super::errors::fixed_invalid;
use super::super::super::super::record::RemovalState;

pub(in crate::storage::maintenance::lifecycle::workspace_gate::transport::prepare) fn state(
    slot: &[u8; SLOT_BYTES],
) -> Result<RemovalState, FixedControlError> {
    let len = u64::from_le_bytes(slot[48..56].try_into().unwrap()) as usize;
    RemovalState::decode(&slot[56..56 + len]).ok_or_else(fixed_invalid)
}
