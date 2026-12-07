use super::hashes;
use super::identity::id_into;
use super::{RemovalState, MAGIC, RECORD_BYTES};

impl RemovalState {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) fn encode(
        self,
    ) -> [u8; RECORD_BYTES] {
        let mut b = [0; RECORD_BYTES];
        b[..8].copy_from_slice(MAGIC);
        if let Self::Removing(s) = self {
            b[8] = 1;
            b[9] = s.kind;
            b[10] = s.name_len;
            id_into(&mut b[16..32], s.root);
            id_into(&mut b[32..48], s.parent);
            b[48..80].copy_from_slice(&s.nonce);
            b[80..112].copy_from_slice(&s.parent_path);
            b[112..120].copy_from_slice(&s.source_epoch.to_le_bytes());
            b[120..128].copy_from_slice(&s.admission_epoch.to_le_bytes());
            b[128..160].copy_from_slice(&s.scope_digest);
            b[160..162].copy_from_slice(&s.present.to_le_bytes());
            b[168..423].copy_from_slice(&s.name);
            for (i, id) in s.entries.into_iter().enumerate() {
                id_into(&mut b[424 + i * 16..440 + i * 16], id);
            }

            hashes::write(&mut b[680..776], s.directory_nonces);
            hashes::write(&mut b[776..1288], s.entry_digests);
        }
        b
    }
}
