mod bytes;

pub(in crate::storage::maintenance::lifecycle::retirement) use self::bytes::{
    decode_header, encode_header,
};

use super::{FileIdentity, BLOCK};

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance::lifecycle::retirement) struct Header {
    pub(in crate::storage::maintenance::lifecycle::retirement) root: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::retirement) writer: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::retirement) control: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::retirement) key: [u8; 64],
    pub(in crate::storage::maintenance::lifecycle::retirement) nonce: [u8; 32],
}
