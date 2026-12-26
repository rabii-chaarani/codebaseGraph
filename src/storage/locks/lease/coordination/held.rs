use super::read_coordination_incarnation;
use crate::{error::NativeError, storage::locks::LockedFile};

impl LockedFile {
    /// Read actual held bytes without creating, repairing or using a shared
    /// cursor. Empty/recreated/torn/unknown headers are unverified, not modern.
    pub(crate) fn coordination_incarnation(&self) -> Result<Option<[u8; 32]>, NativeError> {
        let file = self
            .file
            .as_ref()
            .ok_or_else(|| NativeError::InvalidInput("released lock".into()))?;
        read_coordination_incarnation(file)
    }
}
