mod bytes;

pub(in crate::storage::maintenance_retirement) use self::bytes::{decode_header, encode_header};

use super::{FileIdentity, BLOCK};

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance_retirement) struct Header {
    pub(in crate::storage::maintenance_retirement) root: FileIdentity,
    pub(in crate::storage::maintenance_retirement) writer: FileIdentity,
    pub(in crate::storage::maintenance_retirement) control: FileIdentity,
    pub(in crate::storage::maintenance_retirement) key: [u8; 64],
    pub(in crate::storage::maintenance_retirement) nonce: [u8; 32],
}
