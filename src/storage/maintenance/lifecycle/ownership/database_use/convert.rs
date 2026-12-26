use std::sync::Arc;

use crate::error::NativeError;
use crate::storage::locks::LockedFile;

use super::super::invalid;
use super::DatabaseUseLease;

impl DatabaseUseLease {
    /// Producer conversion retains BOTH guards through the enclosing Direct
    /// session. A member of a shared exclusive group cannot be extracted alone.
    pub(crate) fn into_lock(self) -> Result<LockedFile, NativeError> {
        let mut lock =
            Arc::try_unwrap(self.lock).map_err(|_| invalid("database_use_group_still_shared"))?;
        let family =
            Arc::try_unwrap(self.family).map_err(|_| invalid("database_use_group_still_shared"))?;
        lock.retain(family);
        Ok(lock)
    }
}
