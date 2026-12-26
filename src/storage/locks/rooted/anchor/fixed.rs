use super::RootedDirectory;
use crate::storage::locks::{
    open_fixed_control, FileIdentity, FixedControlError, FixedControlKind, FixedControlProblem,
    FixedControlScratch, FixedFileStamp,
};
use std::path::Path;

impl RootedDirectory {
    pub(crate) fn open_fixed(
        path: &Path,
        expected: FileIdentity,
        write: bool,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, FixedControlError> {
        let directory = open_fixed_control(path, FixedControlKind::Directory, write, scratch)?;
        let identity = FixedFileStamp::capture(&directory, FixedControlKind::Directory)?.identity();
        if identity != expected {
            return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
        }
        Ok(Self::bound(directory, identity))
    }
}
