use super::{put_id, LEGACY_CHECKPOINT_BYTES};
use crate::storage::maintenance::legacy::association::BackupCache;

pub(super) fn write(out: &mut [u8; LEGACY_CHECKPOINT_BYTES], backup: BackupCache) {
    out[11] = 1;
    out[896..928].copy_from_slice(&backup.key);
    out[928..1056].copy_from_slice(&backup.name);
    out[1056] = backup.len;
    put_id(&mut out[1057..1073], backup.directory);
    backup
        .stamp
        .encode_checkpoint((&mut out[1073..1153]).try_into().unwrap());
}
