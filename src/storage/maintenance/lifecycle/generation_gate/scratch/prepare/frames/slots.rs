use crate::error::NativeError;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use {
    crate::storage::maintenance::lifecycle::controls::decode_slot,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

use crate::storage::layout::generation::file_evidence::stamp::stamp;
use crate::storage::maintenance::lifecycle::generation_gate::files::exact::exact;
use crate::storage::maintenance::lifecycle::generation_gate::gate::names::images::START_DATA;
use {
    crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::frames::binding::BoundBinding,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::frames::Slots,
};

pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) fn slots(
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
