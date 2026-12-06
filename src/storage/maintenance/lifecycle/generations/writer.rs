use crate::storage::locks::{
    file_identity, FileIdentity, FixedControlProblem, FixedLockedFile, LockMode, RootedDirectory,
};
use crate::storage::maintenance::lifecycle::admission::AdmissionError;

pub(super) fn acquire(
    root: &RootedDirectory,
    expected: FileIdentity,
) -> Result<FixedLockedFile, AdmissionError> {
    lock(root, b"writer.lock", expected)
}

pub(super) fn lock(
    root: &RootedDirectory,
    name: &[u8],
    expected: FileIdentity,
) -> Result<FixedLockedFile, AdmissionError> {
    let mismatch = || AdmissionError::Invalid(FixedControlProblem::Changed);
    let file = root.open_readonly_file(name)?;
    if file_identity(&file).map_err(|_| mismatch())? != expected {
        return Err(mismatch());
    }
    FixedLockedFile::try_lock(file, LockMode::Exclusive)?
        .ok_or(AdmissionError::Invalid(FixedControlProblem::Busy))
}
