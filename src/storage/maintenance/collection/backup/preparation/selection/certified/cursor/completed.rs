use super::{changed, FixedControlError};
use crate::storage::maintenance::legacy::stream::protocol::header::wire::read::backup::BackupProgress;

pub(super) fn read(bytes: &[u8], stream_len: u64) -> Result<BackupProgress, FixedControlError> {
    let progress = BackupProgress::decode(bytes)?;
    if !progress.done || stream_len != progress.committed_end || progress.committed_end == 0 {
        return Err(changed());
    }
    Ok(progress)
}
