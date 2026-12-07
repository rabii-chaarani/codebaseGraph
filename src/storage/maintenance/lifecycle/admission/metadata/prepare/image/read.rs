mod fixed;

use super::super::super::super::FixedControlScratch;
use super::super::{entries::Slots, AdmissionError};
use super::File;
use crate::storage::maintenance::lifecycle::controls::SLOT_BYTES;

pub(super) fn capture(
    slots: &Slots,
    bytes: &mut [u8],
    scratch: &mut FixedControlScratch,
) -> Result<File, AdmissionError> {
    for (i, file) in slots.data_files.iter().enumerate() {
        let stamp = slots.data[i].stamp.unwrap();
        stamp.recheck(file)?;
        fixed::image(
            file,
            stamp,
            &mut bytes[i * SLOT_BYTES..(i + 1) * SLOT_BYTES],
        )?;
    }
    fixed::selector(&slots.selector, &mut bytes[2 * SLOT_BYTES..], scratch)
}
