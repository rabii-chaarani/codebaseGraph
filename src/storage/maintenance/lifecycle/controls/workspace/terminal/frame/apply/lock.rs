use super::super::Entry;
use super::FixedControlError;
use super::TerminalScopeFrame;
use crate::storage::locks::{FixedControlProblem, FixedControlScratch, FixedLockedFile, LockMode};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::controls::terminal_invalid;

pub(in super::super::super) struct FrameLocks {
    // Fields drop in this order, reversing acquisition on the scope.
    _selector: FixedLockedFile,
    _writers: FixedLockedFile,
    _owner: FixedLockedFile,
}

impl TerminalScopeFrame {
    pub(in super::super::super) fn lock(
        &self,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<FrameLocks, FixedControlError> {
        let owner = self.lock_file(Entry::Owner, scratch, grant)?;
        let writers = self.lock_file(Entry::Writers, scratch, grant)?;
        let selector = self.lock_file(Entry::Selector, scratch, grant)?;
        Ok(FrameLocks {
            _selector: selector,
            _writers: writers,
            _owner: owner,
        })
    }

    fn lock_file(
        &self,
        entry: Entry,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<FixedLockedFile, FixedControlError> {
        grant.take_entry()?;
        let file = self.files.open_for_lock(entry, scratch)?;
        self.files
            .stamp(entry)
            .ok_or_else(terminal_invalid)?
            .recheck(&file)?;
        FixedLockedFile::try_lock(file, LockMode::Exclusive)?
            .ok_or(FixedControlProblem::Busy.into())
    }
}
