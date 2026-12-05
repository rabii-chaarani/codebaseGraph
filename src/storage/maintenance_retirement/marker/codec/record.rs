mod bytes;

pub(in crate::storage::maintenance_retirement) use self::bytes::{decode_record, encode_record};

use super::header::Header;
use super::{FileIdentity, BLOCK};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(in crate::storage::maintenance_retirement) enum Phase {
    Active = 1,
    Retiring = 2,
    Retired = 3,
}
#[derive(Clone, Copy)]
pub(in crate::storage::maintenance_retirement) struct Record {
    pub(in crate::storage::maintenance_retirement) phase: Phase,
    pub(in crate::storage::maintenance_retirement) generation: u64,
    pub(in crate::storage::maintenance_retirement) database: FileIdentity,
    pub(in crate::storage::maintenance_retirement) manifest: FileIdentity,
    pub(in crate::storage::maintenance_retirement) incarnation: [u8; 32],
}
