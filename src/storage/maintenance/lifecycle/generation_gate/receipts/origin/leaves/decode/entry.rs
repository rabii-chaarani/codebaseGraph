use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::leaves::decode::BoundLeaf;
use crate::storage::maintenance::lifecycle::generation_gate::wire::field::field;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::decode::id_get;

pub(super) fn decode(bytes: &[u8]) -> Option<Option<BoundLeaf>> {
    match bytes[0] {
        0 if bytes.iter().all(|value| *value == 0) => Some(None),
        1 if bytes[1..8]
            .iter()
            .chain(&bytes[96..112])
            .all(|value| *value == 0) =>
        {
            Some(Some(BoundLeaf {
                id: id_get(&bytes[8..24]),
                len: u64::from_le_bytes(field(bytes, 24)),
                hash: field(bytes, 32),
                stamp_digest: field(bytes, 64),
            }))
        }
        _ => None,
    }
}
