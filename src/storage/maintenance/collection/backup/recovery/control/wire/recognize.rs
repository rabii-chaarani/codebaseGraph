use super::MAGIC;
use crate::storage::maintenance::legacy::stream::protocol::header::wire::read::backup::BackupProgress;

pub(crate) fn is_backup_payload(payload: &[u8]) -> bool {
    payload.starts_with(MAGIC) || BackupProgress::decode(payload).is_ok()
}
