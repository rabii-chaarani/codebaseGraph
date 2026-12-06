use super::super::payload;
use super::{invalid, Control, FixedControlError, Job, LegacyStreamHeader, FRAME_BYTES};
use crate::storage::maintenance::legacy::guard::checked;

mod header;

pub(super) fn frame(
    bytes: &[u8],
    control: &Control,
    job: &Job,
) -> Result<LegacyStreamHeader, FixedControlError> {
    if &bytes[..8] != b"CGLGFR01"
        || bytes[8] != 7
        || bytes[9..16].iter().any(|byte| *byte != 0)
        || u64::from_le_bytes(bytes[56..64].try_into().unwrap()) != payload::BYTES as u64
        || !checked(bytes)
        || bytes[FRAME_BYTES - 32..] != control.frame
    {
        return Err(invalid());
    }
    header::original(bytes, control, job)
}
