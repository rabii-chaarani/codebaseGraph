use super::super::{
    checksum::{checked, finish},
    identity::{identity, put_identity},
};

use super::{Header, Phase, Record, BLOCK};

const RECORD_MAGIC: &[u8; 8] = b"CGDRTS02";

pub(in crate::storage::maintenance::lifecycle::retirement) fn encode_record(
    header: Header,
    record: Record,
) -> [u8; BLOCK] {
    let mut bytes = [0; BLOCK];
    bytes[..8].copy_from_slice(RECORD_MAGIC);
    bytes[8] = record.phase as u8;
    bytes[16..24].copy_from_slice(&record.generation.to_le_bytes());
    bytes[24..56].copy_from_slice(&header.nonce);
    put_identity(&mut bytes[56..72], record.database);
    put_identity(&mut bytes[72..88], record.manifest);
    bytes[88..120].copy_from_slice(&record.incarnation);
    finish(&mut bytes);
    bytes
}
pub(in crate::storage::maintenance::lifecycle::retirement) fn decode_record(
    header: Header,
    bytes: &[u8; BLOCK],
) -> Option<Record> {
    if !checked(bytes, RECORD_MAGIC)
        || bytes[24..56] != header.nonce
        || bytes[9..16]
            .iter()
            .chain(bytes[120..BLOCK - 32].iter())
            .any(|b| *b != 0)
    {
        return None;
    }
    let phase = match bytes[8] {
        1 => Phase::Active,
        2 => Phase::Retiring,
        3 => Phase::Retired,
        _ => return None,
    };
    Some(Record {
        phase,
        generation: u64::from_le_bytes(bytes[16..24].try_into().ok()?),
        database: identity(&bytes[56..72]),
        manifest: identity(&bytes[72..88]),
        incarnation: bytes[88..120].try_into().ok()?,
    })
}
