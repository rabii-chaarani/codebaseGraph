use super::{FixedControlError, FixedControlProblem, RECORD_BYTES};

pub(super) fn check(bytes: &[u8]) -> Result<(), FixedControlError> {
    if bytes.len() != RECORD_BYTES
        || &bytes[..8] != b"CGLGR002"
        || bytes[9] > 63
        || bytes[12..16].iter().any(|byte| *byte != 0)
    {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}
