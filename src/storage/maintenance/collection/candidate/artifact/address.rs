mod directory;

pub(super) use directory::source_directory;

use super::super::{
    key::{decode_key, encode_key, lower_hex},
    CandidateError,
};
use crate::storage::maintenance::CursorAddress;

pub(in crate::storage::maintenance::collection::candidate::artifact) fn temp_address(
    name: &[u8],
) -> Option<CursorAddress> {
    if name.len() != 134
        || !name.starts_with(b".tmp-")
        || name[69] != b'-'
        || !lower_hex(&name[5..69])
        || !lower_hex(&name[70..])
    {
        return None;
    }
    let mut address = [0; 64];
    address[..32].copy_from_slice(&decode_key(name[5..69].try_into().ok()?));
    address[32..].copy_from_slice(&decode_key(name[70..].try_into().ok()?));
    Some(CursorAddress::from_short(address))
}
pub(in crate::storage::maintenance::collection::candidate::artifact) fn temp_name(
    address: CursorAddress,
) -> Result<[u8; 134], CandidateError> {
    let address = address.as_short().ok_or(CandidateError::InvalidEvidence)?;
    let mut name = [0; 134];
    name[..5].copy_from_slice(b".tmp-");
    name[5..69].copy_from_slice(&encode_key(address[..32].try_into().unwrap()));
    name[69] = b'-';
    name[70..].copy_from_slice(&encode_key(address[32..].try_into().unwrap()));
    Ok(name)
}
