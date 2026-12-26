use super::super::super::source_file::identity;
use super::gate::lock_exclusive;
use {
    crate::storage::locks::FileIdentity, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlProblem, crate::storage::locks::FixedLockedFile,
    crate::storage::locks::RootedDirectory,
};

pub(in crate::storage::maintenance::legacy::guard::reactivate) fn lock_artifact(
    root: &RootedDirectory,
    cache_name: &[u8],
    cache: FileIdentity,
    root_use: FileIdentity,
) -> Result<(RootedDirectory, FixedLockedFile), FixedControlError> {
    let artifact = root.open_directory(cache_name)?;
    let changed = || FixedControlError::Invalid(FixedControlProblem::Changed);
    if artifact.identity() != cache {
        return Err(changed());
    }
    let gate = lock_exclusive(artifact.open_existing(b".use.lock")?)?;
    if identity(gate.file())? != root_use {
        return Err(changed());
    }
    Ok((artifact, gate))
}
