use super::{invalid, Entry, FixedControlError, FixedControlScratch, FrameFiles, WorkspaceControl};
use {
    crate::storage::maintenance::lifecycle::controls::records::committed_payload,
    crate::storage::maintenance::lifecycle::controls::terminal_invalid,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

pub(super) fn read(
    nonce: [u8; 32],
    files: &FrameFiles,
    scratch: &mut FixedControlScratch,
) -> Result<WorkspaceControl, FixedControlError> {
    let selector = files.read::<SELECTOR_BYTES>(Entry::Selector, scratch)?;
    let images = [
        files.read::<SLOT_BYTES>(Entry::Data0, scratch)?,
        files.read::<SLOT_BYTES>(Entry::Data1, scratch)?,
    ];
    let payload =
        committed_payload(&selector, &images, &nonce).ok_or_else(|| invalid("control_commit"))?;
    WorkspaceControl::decode(payload).map_err(|_| terminal_invalid())
}
