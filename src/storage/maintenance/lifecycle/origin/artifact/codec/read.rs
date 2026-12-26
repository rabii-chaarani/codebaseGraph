mod checkpoint;
mod header;

use super::super::super::wire::{field, read_identity};
use super::super::{OriginFacts, OriginScope, FRAME};

pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn decode(
    bytes: &[u8; FRAME],
) -> Option<OriginFacts> {
    let phase = header::phase(bytes)?;
    let payload = read_identity(&bytes[224..240]);
    let byte_len = u64::from_le_bytes(field(bytes, 256));
    let payload_sha256 = field(bytes, 264);
    let payload_stamp = checkpoint::decode(bytes, phase, payload, byte_len, payload_sha256)?;
    Some(OriginFacts {
        scope: decode_scope(bytes),
        key: field(bytes, 64),
        operation_nonce: field(bytes, 96),
        directory: read_identity(&bytes[208..224]),
        payload,
        receipt: read_identity(&bytes[240..256]),
        directory_created: bytes[25] & 1 != 0,
        payload_created: bytes[25] & 2 != 0,
        phase,
        byte_len,
        payload_sha256,
        payload_nonce: field(bytes, 376),
        payload_stamp,
        torn_tail: false,
    })
}

fn decode_scope(bytes: &[u8; FRAME]) -> OriginScope {
    OriginScope {
        root: read_identity(&bytes[128..144]),
        coordination: read_identity(&bytes[144..160]),
        cohort: read_identity(&bytes[160..176]),
        publication_binding: read_identity(&bytes[176..192]),
        selector: read_identity(&bytes[192..208]),
        incarnation: field(bytes, 32),
    }
}
