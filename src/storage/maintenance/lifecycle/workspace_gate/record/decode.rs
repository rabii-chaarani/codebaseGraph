use super::hashes;
use super::identity::id_from;
use super::{spec::RemovalSpec, RemovalState, MAGIC, RECORD_BYTES};

mod fields;

impl RemovalState {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) fn decode(
        b: &[u8],
    ) -> Option<Self> {
        if b.len() != RECORD_BYTES || &b[..8] != MAGIC {
            return None;
        }
        if b[8] == 0 {
            return b[9..].iter().all(|x| *x == 0).then_some(Self::Idle);
        }

        let name = fields::name(b)?;
        let entries = std::array::from_fn(|i| id_from(&b[424 + i * 16..440 + i * 16]));
        Some(Self::Removing(RemovalSpec {
            kind: b[9],
            root: id_from(&b[16..32]),
            parent: id_from(&b[32..48]),
            nonce: b[48..80].try_into().unwrap(),
            parent_path: b[80..112].try_into().unwrap(),
            name,
            name_len: b[10],
            source_epoch: u64::from_le_bytes(b[112..120].try_into().unwrap()),
            admission_epoch: u64::from_le_bytes(b[120..128].try_into().unwrap()),
            scope_digest: b[128..160].try_into().unwrap(),
            present: u16::from_le_bytes(b[160..162].try_into().unwrap()),
            entries,

            directory_nonces: hashes::read(b, 680),
            entry_digests: hashes::read(b, 776),
        }))
    }
}
