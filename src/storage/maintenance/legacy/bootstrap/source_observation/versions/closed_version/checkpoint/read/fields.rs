mod stamp;

use super::LegacyClosedVersion;
use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::legacy::guard::read_id,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
};

pub(super) fn read(
    bytes: &[u8; 512],
    phase: LegacyPhase,
) -> Result<LegacyClosedVersion, FixedControlError> {
    Ok(LegacyClosedVersion {
        root: read_id(&bytes[16..32]),
        state: read_id(&bytes[32..48]),
        gate: read_id(&bytes[48..64]),
        nonce: bytes[64..96].try_into().unwrap(),
        version: u64::from_le_bytes(bytes[96..104].try_into().unwrap()),
        job: bytes[104..136].try_into().unwrap(),
        phase,
        member: read_id(&bytes[136..152]),
        database: stamp::read(bytes[9] & 1 != 0, &bytes[152..232])?,
        manifest: stamp::read(bytes[9] & 2 != 0, &bytes[232..312])?,
        cache: read_id(&bytes[312..328]),
    })
}
