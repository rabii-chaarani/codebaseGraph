use super::{get_id, LegacyIssue, LEGACY_CHECKPOINT_BYTES};
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::legacy::association::{backup_name, fixed, BackupCache};

pub(super) fn read(
    bytes: &[u8; LEGACY_CHECKPOINT_BYTES],
) -> Result<Option<BackupCache>, LegacyIssue> {
    if bytes[11] == 0 {
        if bytes[896..1153].iter().any(|v| *v != 0) {
            return Err(LegacyIssue::Unknown);
        }
        return Ok(None);
    }
    let backup = BackupCache {
        key: bytes[896..928].try_into().unwrap(),
        name: bytes[928..1056].try_into().unwrap(),
        len: bytes[1056],
        directory: get_id(&bytes[1057..1073]),
        stamp: FixedFileStamp::decode_checkpoint((&bytes[1073..1153]).try_into().unwrap())
            .map_err(fixed)?,
    };
    if backup.len > 128
        || !backup_name(backup.key, &backup.name[..usize::from(backup.len)])
        || backup.name[usize::from(backup.len)..]
            .iter()
            .any(|v| *v != 0)
    {
        return Err(LegacyIssue::Unknown);
    }
    Ok(Some(backup))
}
