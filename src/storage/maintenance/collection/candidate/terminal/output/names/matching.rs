mod control;

use crate::storage::locks::{created_file_nonce, file_identity, FileIdentity, RootedDirectory};
use crate::storage::maintenance::collection::candidate::absent;
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;
pub(in crate::storage::maintenance::collection::candidate::terminal::output) use control::workspace_control_present;

pub(in crate::storage::maintenance::collection::candidate::terminal::output) fn workspace_file_matches(
    parent: &RootedDirectory,
    name: &[u8],
    id: FileIdentity,
    nonce: [u8; 32],
) -> std::io::Result<bool> {
    match parent.open_readonly_file(name) {
        Ok(file) => Ok(file_identity(&file).map_err(|error| match error {
            crate::error::NativeError::Io(error) => error,
            _ => std::io::Error::from(std::io::ErrorKind::InvalidData),
        })? == id
            && created_file_nonce(&file)? == Some(nonce)),
        Err(e) if absent(&e) => Ok(false),
        Err(e) => Err(e),
    }
}
