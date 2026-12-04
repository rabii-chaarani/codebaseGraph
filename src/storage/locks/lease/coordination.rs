use super::LockedFile;
use crate::error::NativeError;
#[cfg(windows)]
use crate::storage::locks::created_file_nonce;
use crate::storage::locks::{file_link_count, LockMode};
use fs2::FileExt;
use std::fs::File;

// Fixed creation-generation header for persisted root cohort bindings. Native
// (device,inode) pairs can be recycled once all descriptors to a removed empty
// lock close; those numeric pairs alone do not identify a file's creation.
pub(crate) const COORDINATION_HEADER_BYTES: usize = 72;
const COORDINATION_HEADER_MAGIC: &[u8; 8] = b"CGCOOR02";
pub(crate) fn encode_coordination_incarnation(
    incarnation: [u8; 32],
) -> [u8; COORDINATION_HEADER_BYTES] {
    use sha2::{Digest, Sha256};
    let mut bytes = [0; COORDINATION_HEADER_BYTES];
    bytes[..8].copy_from_slice(COORDINATION_HEADER_MAGIC);
    bytes[8..40].copy_from_slice(&incarnation);
    let checksum = Sha256::digest(&bytes[..40]);
    bytes[40..].copy_from_slice(&checksum);
    bytes
}
fn decode_coordination_incarnation(bytes: &[u8]) -> Option<[u8; 32]> {
    use sha2::{Digest, Sha256};
    if bytes.len() != COORDINATION_HEADER_BYTES
        || &bytes[..8] != COORDINATION_HEADER_MAGIC
        || Sha256::digest(&bytes[..40]).as_slice() != &bytes[40..]
    {
        return None;
    }
    bytes[8..40].try_into().ok()
}
impl LockedFile {
    /// Called only by the genuine fresh-root creator, or a future explicit
    /// controlled-migration operation, while owning actual EXCLUSIVE exclusion.
    /// Mere file emptiness, ordinary use and observational checks never call it.
    pub(crate) fn initialize_creation_incarnation(
        &self,
        incarnation: [u8; 32],
    ) -> Result<(), NativeError> {
        use std::io::{Seek, SeekFrom, Write};
        if self.mode != LockMode::Exclusive || !self.is_current()? {
            return Err(NativeError::InvalidInput(
                "coordination_creation_not_exclusive".into(),
            ));
        }
        let mut file = self
            .file
            .as_ref()
            .ok_or_else(|| NativeError::InvalidInput("released lock".into()))?;
        if file.metadata()?.len() != 0 {
            return Err(NativeError::InvalidInput(
                "coordination_creation_not_empty".into(),
            ));
        }
        let bytes = encode_coordination_incarnation(incarnation);
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        if !self.is_current()? {
            return Err(NativeError::InvalidInput(
                "coordination_creation_changed".into(),
            ));
        }
        Ok(())
    }

    /// Read actual held bytes without creating, repairing or using a shared
    /// cursor. Empty/recreated/torn/unknown headers are unverified, not modern.
    pub(crate) fn coordination_incarnation(&self) -> Result<Option<[u8; 32]>, NativeError> {
        let file = self
            .file
            .as_ref()
            .ok_or_else(|| NativeError::InvalidInput("released lock".into()))?;
        read_coordination_incarnation(file)
    }

    /// Windows LockFileEx layers locks rather than atomically converting them.
    /// Fresh creation is durable before this gap and no producer effect has
    /// started; reacquire Shared and revalidate the current stable inode.
    pub(crate) fn share_after_creation(mut self) -> Result<Self, NativeError> {
        if self.mode != LockMode::Exclusive || !self.companions.is_empty() {
            return Err(NativeError::InvalidInput(
                "coordination_creation_mode_mismatch".into(),
            ));
        }
        let file = self
            .file
            .as_ref()
            .ok_or_else(|| NativeError::InvalidInput("released lock".into()))?;
        #[cfg(windows)]
        FileExt::unlock(file)?;
        FileExt::lock_shared(file)?;
        self.mode = LockMode::Shared;
        if !self.is_current()? {
            return Err(NativeError::InvalidInput(
                "coordination_creation_changed".into(),
            ));
        }
        Ok(self)
    }
}
pub(in crate::storage::locks) fn read_coordination_header(
    file: &File,
    bytes: &mut [u8; COORDINATION_HEADER_BYTES],
) -> Result<bool, std::io::Error> {
    if file.metadata()?.len() != COORDINATION_HEADER_BYTES as u64 {
        return Ok(false);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.read_exact_at(bytes, 0)?;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut read = 0;
        while read < bytes.len() {
            let count = file.seek_read(&mut bytes[read..], read as u64)?;
            if count == 0 {
                return Ok(false);
            }
            read += count;
        }
    }
    #[cfg(not(any(unix, windows)))]
    return Ok(false);
    Ok(file.metadata()?.len() == COORDINATION_HEADER_BYTES as u64)
}
pub(crate) fn read_coordination_incarnation(file: &File) -> Result<Option<[u8; 32]>, NativeError> {
    if file_link_count(file)? != 1 {
        return Ok(None);
    }
    let mut bytes = [0; COORDINATION_HEADER_BYTES];
    match read_coordination_header(file, &mut bytes) {
        Ok(true) => {}
        Ok(false) => return Ok(None),
        #[cfg(windows)]
        Err(error) if error.raw_os_error() == Some(33) => {
            // A live owner excludes data reads on another handle. Its durable
            // birth nonce is also available as metadata without weakening locks.
            return Ok(created_file_nonce(file)?);
        }
        Err(error) => return Err(error.into()),
    }
    Ok(decode_coordination_incarnation(&bytes))
}
