use super::BackupRestoreRecord;
use crate::storage::maintenance::collection::journal::record;

impl BackupRestoreRecord {
    pub(crate) fn encode(&self) -> [u8; 512] {
        let mut b = [0; 512];
        b[..8].copy_from_slice(b"CGBKR001");
        b[8] = self.stage;
        b[16..24].copy_from_slice(&self.source_epoch.to_le_bytes());
        for (at, id) in [
            (24, self.root),
            (40, self.shard),
            (56, self.source),
            (184, self.destination),
        ] {
            record::write_identity(&mut b, at, id);
        }
        self.payload
            .encode_checkpoint((&mut b[72..152]).try_into().unwrap());
        b[152..184].copy_from_slice(&self.digest);
        b[200..232].copy_from_slice(&self.operation);
        b[232] = self.name_len;
        b[233..361].copy_from_slice(&self.name);
        record::seal(&mut b);
        b
    }
}
