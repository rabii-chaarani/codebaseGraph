use super::super::{
    invalid, open_fixed_control, AdmissionError, FixedControlScratch, FixedLockedFile, Kind,
    LockMode, MutationGrant, Problem,
};
use super::Entry;

impl Entry {
    pub(in crate::storage::maintenance::lifecycle::admission) fn lock(
        &self,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<FixedLockedFile, AdmissionError> {
        grant.take_entry()?;
        let file = open_fixed_control(&self.path, Kind::File, true, scratch)?;
        self.stamp
            .ok_or_else(|| invalid(Problem::InvalidRecord))?
            .recheck(&file)?;
        FixedLockedFile::try_lock(file, LockMode::Exclusive)?.ok_or_else(|| invalid(Problem::Busy))
    }
}
