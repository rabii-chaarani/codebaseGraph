#[cfg(test)]
use crate::storage::locks::LockedFile;
use crate::storage::locks::{
    FixedControlError, FixedFileStamp, FixedLockedFile, LockMode, COORDINATION_HEADER_BYTES,
};

pub(in crate::storage) enum EpochLock<'a> {
    #[cfg(test)]
    Legacy(&'a LockedFile),
    Fixed(&'a FixedLockedFile),
}
impl EpochLock<'_> {
    pub(super) fn matches_fixed_current(
        &self,
        stamp: &FixedFileStamp,
        mode: LockMode,
    ) -> Result<bool, FixedControlError> {
        // Both call paths use the guard that the caller already holds.
        // Reopening a control to acquire another lock would change its lifetime.
        match self {
            #[cfg(test)]
            Self::Legacy(lock) => lock.matches_fixed_current(stamp, mode),
            Self::Fixed(lock) => lock.matches_fixed_current(stamp, mode),
        }
    }
    pub(super) fn matches_fixed_header(
        &self,
        header: &[u8; COORDINATION_HEADER_BYTES],
    ) -> Result<bool, FixedControlError> {
        // Validate the incarnation on the held file, so replacement of the
        // path cannot make another lock satisfy the captured header.
        match self {
            #[cfg(test)]
            Self::Legacy(lock) => lock.matches_fixed_header(header),
            Self::Fixed(lock) => lock.matches_fixed_header(header),
        }
    }
}
