use super::super::super::wire::checked;
use super::super::SOURCE_CAPSULE_BYTES;
use {crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem};

pub(super) fn read(bytes: &[u8; SOURCE_CAPSULE_BYTES]) -> Result<u8, FixedControlError> {
    let mode = bytes[8];
    if &bytes[..8] != b"CGLGCR01"
        || !checked(bytes)
        || !(1..=3).contains(&mode)
        || bytes[9..16]
            .iter()
            .chain(&bytes[2064..2080])
            .any(|byte| *byte != 0)
    {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(mode)
}
