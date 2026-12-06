use super::super::super::COMMIT_BYTES;
use super::PrimaryPublicationScratch;
use std::fs::File;

mod range;

pub(super) fn publish(
    selector: &File,
    data: &File,
    scratch: &mut PrimaryPublicationScratch,
) -> std::io::Result<()> {
    // The intent holds the entire next image before the slot is changed.
    // Committing last preserves both independent selector witnesses.
    range::write(
        selector,
        COMMIT_BYTES as u64,
        &scratch.intent,
        &mut scratch.readback,
    )?;
    range::write(data, 0, &scratch.slot, &mut scratch.readback)?;
    range::write(selector, 0, &scratch.commit, &mut scratch.readback)
}
