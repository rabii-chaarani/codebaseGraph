use super::LegacyClosedVersion;
use crate::storage::maintenance::legacy::guard::id;

pub(super) fn write(version: &LegacyClosedVersion, out: &mut [u8; 512]) {
    id(&mut out[16..32], version.root);
    id(&mut out[32..48], version.state);
    id(&mut out[48..64], version.gate);
    out[64..96].copy_from_slice(&version.nonce);
    out[96..104].copy_from_slice(&version.version.to_le_bytes());
    out[104..136].copy_from_slice(&version.job);
    id(&mut out[136..152], version.member);
    id(&mut out[312..328], version.cache);
}
