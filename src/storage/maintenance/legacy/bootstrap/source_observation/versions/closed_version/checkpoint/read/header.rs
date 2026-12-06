use super::super::MAGIC;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::checked,
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
};

pub(super) fn phase(bytes: &[u8; 512]) -> Result<LegacyPhase, FixedControlError> {
    if &bytes[..8] != MAGIC
        || !checked(bytes)
        || bytes[9] > 3
        || bytes[10..16]
            .iter()
            .chain(bytes[328..480].iter())
            .any(|byte| *byte != 0)
    {
        return Err(invalid(Problem::InvalidRecord));
    }
    match bytes[8] {
        1 => Ok(LegacyPhase::Preparing),
        2 => Ok(LegacyPhase::Retiring),
        3 => Ok(LegacyPhase::Removed),
        _ => Err(invalid(Problem::InvalidRecord)),
    }
}
