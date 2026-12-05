mod prepared;
mod replay;

use super::{residue::cleanup_candidate_set, DirectStore};
use crate::error::NativeError;

impl DirectStore {
    pub(super) fn publish_candidate_with_lock(&self) -> Result<(), NativeError> {
        self.layout.ensure_parents()?;
        self.recover_with_lock()?;
        let journal = self.prepare_journal()?;
        self.write_journal(&journal)?;
        self.resume_publish(journal)?;
        self.remove_journal_and_shadows()?;
        cleanup_candidate_set(&self.layout)
    }
}
