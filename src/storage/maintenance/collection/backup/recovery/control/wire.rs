use crate::storage::maintenance::collection::backup::RestoreControl;

mod allocate;
mod decode;
mod encode;
mod envelope;
mod recognize;

pub(in crate::storage::maintenance::collection::backup) use allocate::boxed_restore_control;
pub(crate) use recognize::is_backup_payload;

const BACKUP_CONTROL_BYTES: usize = 2048;
const DIGEST_OFFSET: usize = 2016;
const MAGIC: &[u8; 8] = b"CGBACK01";
type Bytes = [u8; BACKUP_CONTROL_BYTES];
