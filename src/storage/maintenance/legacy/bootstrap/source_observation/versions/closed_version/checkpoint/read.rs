mod fields;
mod header;

use super::super::LegacyClosedVersion;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::invalid;

impl LegacyClosedVersion {
    pub(crate) fn decode_checkpoint(bytes: &[u8; 512]) -> Result<Self, FixedControlError> {
        let phase = header::phase(bytes)?;
        let version = fields::read(bytes, phase)?;
        if version.version == 0 {
            return Err(invalid(Problem::InvalidRecord));
        }
        Ok(version)
    }
}
