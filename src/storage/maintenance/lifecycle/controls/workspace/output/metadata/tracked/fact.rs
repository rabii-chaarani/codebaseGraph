use super::{ControlName, FileIdentity, WorkspaceCreatedControl, WorkspaceOutputBinding};
use crate::storage::locks::created_file_nonce;
use sha2::Digest;
use std::io;

/// Evidence returned only after verifying the creator's exact writes and
/// completing publication while it still owns the workspace writer guards.
pub(crate) struct WorkspaceControlPublication {
    pub(in crate::storage::maintenance::lifecycle::controls) binding: WorkspaceOutputBinding,
    intended: ControlName,
    pub(in crate::storage::maintenance::lifecycle::controls) len: u64,
    pub(in crate::storage::maintenance::lifecycle::controls) digest: [u8; 32],
    pub(in crate::storage::maintenance::lifecycle::controls) receipt: Option<FileIdentity>,
}

impl WorkspaceControlPublication {
    pub(in crate::storage::maintenance::lifecycle::controls) fn intended_name(&self) -> &[u8] {
        self.intended.as_bytes()
    }
}

impl WorkspaceCreatedControl {
    pub(in super::super) fn publication(&self) -> io::Result<Option<WorkspaceControlPublication>> {
        let file = self.fresh.file();
        let len = self.accepted;
        let valid = len
            .is_some_and(|len| file.metadata().is_ok_and(|metadata| metadata.len() == len))
            && created_file_nonce(file)? == Some(self.binding.operation);
        let digest = self.hash.clone().finalize().into();
        Ok(valid.then(|| WorkspaceControlPublication {
            binding: self.binding,
            intended: self.intended,
            len: len.expect("accepted length checked"),
            digest,
            receipt: self.receipt.get(),
        }))
    }
}
