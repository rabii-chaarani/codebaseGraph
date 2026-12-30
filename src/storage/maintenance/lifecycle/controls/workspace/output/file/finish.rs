use super::super::completed::WorkspaceCompletedOutput;
use super::WorkspaceOutputFile;
use crate::error::NativeError;
use sha2::Digest;

mod observe;
pub(in super::super) mod readback;

impl WorkspaceOutputFile {
    pub(crate) fn finish(self) -> Result<WorkspaceCompletedOutput, NativeError> {
        self.file.sync_all()?;
        self.scope.revalidate()?;
        let (stamp, accepted) = observe::ready(&self)?;
        let expected = self.hash.finalize().into();
        let digest = readback::verify(&self.file, stamp, accepted, expected)?;
        Ok(WorkspaceCompletedOutput {
            file: self.file,
            scope: self.scope,
            parent: self.parent,
            binding: self.binding,
            len: accepted,
            digest,
        })
    }
}
