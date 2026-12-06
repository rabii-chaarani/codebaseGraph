use crate::storage::locks::{FixedControlError, FixedControlKind, FixedFileStamp};
use {
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

use super::super::super::read::image;
use super::files::ControlFiles;

pub(super) struct Frames {
    pub(super) source: [FixedFileStamp; 4],
    pub(super) selector: [u8; SELECTOR_BYTES],
    pub(super) data: [[u8; SLOT_BYTES]; 2],
}

pub(super) fn read(files: &ControlFiles) -> Result<Frames, FixedControlError> {
    let input = [
        &files.binding_file,
        &files.selector,
        &files.slots[0],
        &files.slots[1],
    ];
    let source = [
        FixedFileStamp::capture(input[0], FixedControlKind::File)?,
        FixedFileStamp::capture(input[1], FixedControlKind::File)?,
        FixedFileStamp::capture(input[2], FixedControlKind::File)?,
        FixedFileStamp::capture(input[3], FixedControlKind::File)?,
    ];
    let selector = image::<SELECTOR_BYTES>(input[1])?;
    let data = [
        image::<SLOT_BYTES>(input[2])?,
        image::<SLOT_BYTES>(input[3])?,
    ];
    for (stamp, file) in source.iter().zip(input) {
        stamp.recheck(file)?;
    }
    Ok(Frames {
        source,
        selector,
        data,
    })
}
