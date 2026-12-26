use crate::storage::maintenance::collection::backup::{
    changed, CleanupMemory, FixedControlError, PreparedPrivateMetadata,
};

use sha2::{Digest, Sha256};

#[inline(never)]
pub(in crate::storage::maintenance::collection::backup) fn association_prefix_digest(
    metadata: &PreparedPrivateMetadata,
    len: u64,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<[u8; 32], FixedControlError> {
    let _floor = memory.reserve(8192).map_err(FixedControlError::Resource)?;
    if metadata.stream_len() != len {
        return Err(changed());
    }
    let mut hash = Sha256::new();
    let mut bytes = [0; 4096];
    let mut offset = 0u64;
    while offset < len {
        if cancel() {
            return Err(changed());
        }
        let n = (len - offset).min(bytes.len() as u64) as usize;
        metadata.read_stream_exact(offset, &mut bytes[..n])?;
        hash.update(&bytes[..n]);
        offset += n as u64;
    }
    Ok(hash.finalize().into())
}
