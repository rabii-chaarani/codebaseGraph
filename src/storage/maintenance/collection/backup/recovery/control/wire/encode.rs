use crate::storage::maintenance::collection::backup::SAVED_CURSOR_BYTES;

use super::{envelope, Bytes, RestoreControl, BACKUP_CONTROL_BYTES, MAGIC};

mod optional;

impl RestoreControl {
    pub(in crate::storage::maintenance::collection::backup) fn encode(&self) -> Bytes {
        let mut out = [0; BACKUP_CONTROL_BYTES];
        out[..8].copy_from_slice(MAGIC);
        out[8..8 + SAVED_CURSOR_BYTES].copy_from_slice(&self.cursor);
        out[1120..1632].copy_from_slice(&self.record.encode());
        self.database
            .encode_checkpoint((&mut out[1632..1712]).try_into().unwrap());
        self.manifest
            .encode_checkpoint((&mut out[1712..1792]).try_into().unwrap());
        out[1792..1824].copy_from_slice(&self.association);
        out[1824..1832].copy_from_slice(&self.epoch.to_le_bytes());
        optional::set(&mut out, self.source_receipt, self.prefix);
        envelope::seal(&mut out);
        out
    }
}
