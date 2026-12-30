mod producer;

use super::DirectStore;
#[cfg(test)]
use super::DirectWriteSession;
use crate::error::NativeError;

impl DirectStore {
    pub(crate) fn syntax_authority(
        &self,
    ) -> Result<crate::storage::locks::WriterLease, NativeError> {
        let writer = self.prepare_producer(false)?;
        self.recover_with_lock()?;
        Ok(writer)
    }
}
#[cfg(test)]
impl DirectStore {
    pub(crate) fn begin_write(&self) -> Result<DirectWriteSession, NativeError> {
        self.begin_write_with_rebuild(false)
    }

    pub(crate) fn begin_write_explicit_rebuild(&self) -> Result<DirectWriteSession, NativeError> {
        self.begin_write_with_rebuild(true)
    }

    fn begin_write_with_rebuild(
        &self,
        explicit_rebuild: bool,
    ) -> Result<DirectWriteSession, NativeError> {
        let writer = self.prepare_producer(explicit_rebuild)?;
        self.recover_with_lock()?;
        self.cleanup_candidate_set()?;
        Ok(DirectWriteSession::new(self.clone(), writer))
    }
}
