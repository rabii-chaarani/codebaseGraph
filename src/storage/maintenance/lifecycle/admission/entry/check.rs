use super::super::{
    invalid, open_fixed_control, AdmissionError, FixedControlScratch, FixedFileStamp, Kind,
    MutationGrant, Path, Problem,
};
use super::Entry;

impl Entry {
    pub(in crate::storage::maintenance::lifecycle::admission) fn check(
        &self,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        check_entry(&self.path, self.kind, self.stamp, scratch, grant)
    }
}
pub(in crate::storage::maintenance::lifecycle::admission) fn check_entry(
    path: &Path,
    kind: Kind,
    stamp: Option<FixedFileStamp>,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    grant.take_entry()?;
    check_entry_identity(path, kind, stamp, scratch)
}
pub(in crate::storage::maintenance::lifecycle::admission) fn check_entry_identity(
    path: &Path,
    kind: Kind,
    stamp: Option<FixedFileStamp>,
    scratch: &mut FixedControlScratch,
) -> Result<(), AdmissionError> {
    match (open_fixed_control(path, kind, false, scratch), stamp) {
        (Ok(file), Some(stamp)) => stamp.recheck(&file),
        (Err(AdmissionError::Io(error)), None) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(())
        }
        (Err(error), _) => Err(error),
        _ => Err(invalid(Problem::Changed)),
    }
}
