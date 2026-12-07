use super::super::words::put_id;
use super::super::LegacyConfirmationVersion;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

pub(super) fn write(out: &mut [u8; 512], version: LegacyConfirmationVersion) {
    out[12] = 1;
    put_id(&mut out[240..], version.state);
    put_id(&mut out[256..], version.gate);
    out[272..304].copy_from_slice(&version.nonce);
    out[304..312].copy_from_slice(&version.version.to_le_bytes());
    out[312..344].copy_from_slice(&version.job);
    out[344] = match version.phase {
        LegacyPhase::Active => 0,
        LegacyPhase::Preparing => 1,
        LegacyPhase::Retiring => 2,
        LegacyPhase::Removed => 3,
    };
}
