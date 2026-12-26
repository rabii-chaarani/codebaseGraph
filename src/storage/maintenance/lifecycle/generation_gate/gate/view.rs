use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use {
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

use crate::storage::maintenance::lifecycle::generation_gate::gate::state::GateState;

pub(in crate::storage::maintenance::lifecycle::generation_gate) mod select;
mod source;

pub(in crate::storage::maintenance::lifecycle::generation_gate) fn read_gate_state(
    root: &RootedDirectory,
    selector: FileIdentity,
    slots: [FileIdentity; 2],
    nonce: &[u8; 32],
) -> Result<(CommitFact, GateState), NativeError> {
    let (_selector_file, selector) = source::selector(root, selector)?;
    let mut data = [[0; SLOT_BYTES]; 2];
    for (index, slot) in data.iter_mut().enumerate() {
        *slot = source::slot(root, slots[index], index)?;
    }
    select::committed(&selector, &data, nonce)
}
