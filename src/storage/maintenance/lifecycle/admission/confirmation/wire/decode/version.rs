use super::super::words::get_id;
use super::super::{invalid, AdmissionError, LegacyConfirmationVersion, Problem};
use super::fields::absent;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

pub(super) fn decode(
    input: &[u8; 512],
) -> Result<Option<LegacyConfirmationVersion>, AdmissionError> {
    if input[12] == 0 {
        return absent(&input[240..345]);
    }
    Ok(Some(LegacyConfirmationVersion {
        state: get_id(&input[240..256]),
        gate: get_id(&input[256..272]),
        nonce: input[272..304].try_into().unwrap(),
        version: u64::from_le_bytes(input[304..312].try_into().unwrap()),
        job: input[312..344].try_into().unwrap(),
        phase: phase(input[344])?,
    }))
}

fn phase(byte: u8) -> Result<LegacyPhase, AdmissionError> {
    match byte {
        0 => Ok(LegacyPhase::Active),
        1 => Ok(LegacyPhase::Preparing),
        2 => Ok(LegacyPhase::Retiring),
        3 => Ok(LegacyPhase::Removed),
        _ => Err(invalid(Problem::InvalidRecord)),
    }
}
