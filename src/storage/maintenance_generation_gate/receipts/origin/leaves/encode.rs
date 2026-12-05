use crate::storage::maintenance_generation_gate::receipts::origin::leaves::{
    BoundLeaf, ORIGIN_BYTES, PAYLOADS, SIZE, START,
};
use crate::storage::maintenance_generation_gate::wire::identity::encode::id_put;

pub(in crate::storage::maintenance_generation_gate::receipts::origin) fn encode(
    bytes: &mut [u8; ORIGIN_BYTES],
    leaves: &[Option<BoundLeaf>; PAYLOADS],
) {
    for (index, leaf) in leaves.iter().enumerate() {
        if let Some(leaf) = leaf {
            let at = START + index * SIZE;
            bytes[at] = 1;
            id_put(&mut bytes[at + 8..at + 24], leaf.id);
            bytes[at + 24..at + 32].copy_from_slice(&leaf.len.to_le_bytes());
            bytes[at + 32..at + 64].copy_from_slice(&leaf.hash);
            bytes[at + 64..at + 96].copy_from_slice(&leaf.stamp_digest);
        }
    }
}
