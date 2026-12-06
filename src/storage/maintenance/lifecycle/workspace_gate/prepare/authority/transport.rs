use crate::storage::locks::{FileIdentity, FixedControlError, RootedDirectory};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use super::super::super::transport::Transport;

#[inline(never)]
pub(super) fn boxed(
    parent: &RootedDirectory,
    reference: (FileIdentity, FileIdentity, [u8; 32], FileIdentity),
    gate: FileIdentity,
    memory: &CleanupMemory,
) -> Result<MemoryBox<Transport>, FixedControlError> {
    let transport = Transport::prepare(parent, reference, gate, memory)?;
    MemoryBox::new(transport, memory).map_err(FixedControlError::Resource)
}
