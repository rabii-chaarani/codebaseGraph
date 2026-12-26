use super::super::addresses::GATE;
use crate::error::NativeError;
use std::fs::File;
use std::path::PathBuf;
use {
    crate::storage::locks::FileIdentity, crate::storage::locks::FixedFileStamp,
    crate::storage::locks::LockedFile,
};

/// A current OS Shared use lease; it is retained through producer/native use.
#[derive(Debug)]
pub(crate) struct LegacySourceUseGuard {
    pub(super) gate: LockedFile,
    pub(super) state: File,
    pub(super) _root_pin: File,
    pub(super) state_stamp: FixedFileStamp,
    pub(super) root: PathBuf,
    pub(super) nonce: [u8; 32],
}

impl LegacySourceUseGuard {
    pub(super) fn gate_file(&self) -> Result<File, NativeError> {
        Ok(File::open(
            self.root.join(std::str::from_utf8(GATE).unwrap()),
        )?)
    }
}

pub(super) fn verify_gate(gate: &LockedFile, identity: FileIdentity) -> Result<(), NativeError> {
    if identity != gate.identity()? || !gate.is_current()? {
        return Err(NativeError::InvalidInput(
            "legacy source gate changed".into(),
        ));
    }
    Ok(())
}
