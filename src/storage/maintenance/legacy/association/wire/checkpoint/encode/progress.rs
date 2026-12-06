use super::{LegacyCheckpoint, LEGACY_CHECKPOINT_BYTES};
use crate::storage::maintenance::legacy::association::wire::integer::put_u64;

pub(super) fn write(out: &mut [u8; LEGACY_CHECKPOINT_BYTES], checkpoint: &LegacyCheckpoint) {
    put_u64(&mut out[736..], checkpoint.files.start);
    put_u64(&mut out[744..], checkpoint.files.end);
    put_u64(&mut out[752..], checkpoint.next);
    if let Some(previous) = checkpoint.previous {
        put_u64(&mut out[760..], previous.start);
        put_u64(&mut out[768..], previous.end);
    }
    put_u64(&mut out[776..], checkpoint.count);
    out[784..816].copy_from_slice(&checkpoint.chain);
    out[816..848].copy_from_slice(&checkpoint.database_sha256);
    out[848..880].copy_from_slice(&checkpoint.manifest_sha256);
}
