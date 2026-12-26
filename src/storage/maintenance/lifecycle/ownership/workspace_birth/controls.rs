use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity, LockedFile, RootedDirectory};
use {
    crate::storage::maintenance::lifecycle::controls::initialize_creation_controls,
    crate::storage::maintenance::lifecycle::controls::PublicationFactoryScratch,
    crate::storage::maintenance::lifecycle::controls::WorkspaceControl,
    crate::storage::maintenance::lifecycle::controls::BINDING_NAME,
};

use super::super::FreshPublicationRoot;

pub(super) fn publish(
    anchor: &RootedDirectory,
    owner: &LockedFile,
    nonce: [u8; 32],
) -> Result<Option<FileIdentity>, NativeError> {
    let creation = FreshPublicationRoot {
        anchor,
        root_use: owner,
        incarnation: nonce,
    };
    let mut scratch = PublicationFactoryScratch::new();
    if initialize_creation_controls(
        &creation,
        &mut scratch,
        &WorkspaceControl::building().encode(),
    )
    .is_err()
    {
        return Ok(None);
    }
    file_identity(&anchor.open_readonly_file(BINDING_NAME)?).map(Some)
}
