use super::super::{checksum::checked, identity::identity};
#[cfg(test)]
use super::super::{checksum::finish, identity::put_identity};

use super::{Header, BLOCK};

const HEADER_MAGIC: &[u8; 8] = b"CGDRTH02";

#[cfg(test)]
pub(in crate::storage::maintenance::lifecycle::retirement) fn encode_header(
    header: Header,
) -> [u8; BLOCK] {
    let mut bytes = [0; BLOCK];
    bytes[..8].copy_from_slice(HEADER_MAGIC);
    put_identity(&mut bytes[8..24], header.root);
    put_identity(&mut bytes[24..40], header.writer);
    put_identity(&mut bytes[40..56], header.control);
    bytes[56..120].copy_from_slice(&header.key);
    bytes[120..152].copy_from_slice(&header.nonce);
    finish(&mut bytes);
    bytes
}
pub(in crate::storage::maintenance::lifecycle::retirement) fn decode_header(
    bytes: &[u8; BLOCK],
) -> Option<Header> {
    if !checked(bytes, HEADER_MAGIC) || bytes[152..BLOCK - 32].iter().any(|b| *b != 0) {
        return None;
    }
    let key = bytes[56..120].try_into().ok()?;
    Some(Header {
        root: identity(&bytes[8..24]),
        writer: identity(&bytes[24..40]),
        control: identity(&bytes[40..56]),
        key,
        nonce: bytes[120..152].try_into().ok()?,
    })
}
