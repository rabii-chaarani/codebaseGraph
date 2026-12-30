mod bytes;

pub(in crate::storage::maintenance::lifecycle::retirement) use self::bytes::{
    decode_record, encode_record,
};

use super::header::Header;
use super::{FileIdentity, BLOCK};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(in crate::storage::maintenance::lifecycle::retirement) enum Phase {
    Active = 1,
    Retiring = 2,
    Retired = 3,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::storage::maintenance::lifecycle::retirement) struct Record {
    pub(in crate::storage::maintenance::lifecycle::retirement) phase: Phase,
    pub(in crate::storage::maintenance::lifecycle::retirement) generation: u64,
    pub(in crate::storage::maintenance::lifecycle::retirement) database: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::retirement) manifest: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::retirement) incarnation: [u8; 32],
}
