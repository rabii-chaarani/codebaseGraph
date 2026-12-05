use crate::error::NativeError;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance_controls::{decode_slot, SLOT_BYTES};

use crate::storage::maintenance_generation_gate::files::exact::exact;
use crate::storage::maintenance_generation_gate::files::stamp::stamp;
use crate::storage::maintenance_generation_gate::gate::names::images::START_DATA;
use crate::storage::maintenance_generation_gate::scratch::prepare::frames::{
    binding::BoundBinding, Slots,
};

pub(in crate::storage::maintenance_generation_gate::scratch::prepare) fn slots(
    root: &RootedDirectory,
    binding: &BoundBinding,
    selector_stamp: FixedFileStamp,
) -> Result<Slots, NativeError> {
    let mut stamps = [selector_stamp; 2];
    let mut images = [[0; SLOT_BYTES]; 2];
    let mut decoded = [None; 2];
    for (index, name) in START_DATA.into_iter().enumerate() {
        let file = root.open_readonly_file(name)?;
        stamps[index] = stamp(&file)?;
        if stamps[index].identity() != binding.fact.data[index] {
            return Err(NativeError::InvalidInput(
                "generation_gate_slot_changed".into(),
            ));
        }
        images[index] = exact(&file)?;
        decoded[index] = decode_slot(&images[index], &binding.fact.nonce).ok();
    }
    Ok(Slots {
        stamps,
        images,
        decoded,
    })
}
