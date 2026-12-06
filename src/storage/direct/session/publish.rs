use super::DirectWriteSession;
use crate::error::NativeError;

impl DirectWriteSession {
    pub(crate) fn publish(&mut self) -> Result<(), NativeError> {
        let result = self.store.publish_candidate_with_lock();
        if result.is_ok() || self.store.layout.journal_path().exists() {
            self.finished = true;
        }
        if result.is_ok() {
            // Publication is committed even if optional lifecycle attestation fails.
            self.retirement_issue = self
                .writer_lease()
                .and_then(|writer| {
                    crate::storage::maintenance::lifecycle::retirement::mark_explicit_direct_rebuild_active(
                        &self.store.layout,
                        writer,
                    )
                })
                .err();
        }
        result
    }

    pub(crate) fn take_retirement_issue(&mut self) -> Option<NativeError> {
        self.retirement_issue.take()
    }
}
