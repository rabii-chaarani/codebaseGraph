use super::super::{NativeError, ReferenceDomain};
use crate::storage::locks::{file_identity, FileIdentity, RootedDirectory};
use std::io::Write;
use {
    crate::storage::maintenance::lifecycle::controls::WorkspaceBinding,
    crate::storage::maintenance::lifecycle::controls::WORKSPACE_DOMAIN_NAME,
    crate::storage::maintenance::lifecycle::controls::WORKSPACE_SCOPE_NAME,
};

pub(super) fn records(
    root: &RootedDirectory,
    domain: &ReferenceDomain,
    binding: &WorkspaceBinding,
) -> Result<FileIdentity, NativeError> {
    let mut domain_file = root.create_new(WORKSPACE_DOMAIN_NAME)?;
    serde_json::to_writer(&mut domain_file, domain)?;
    domain_file.sync_all()?;
    let mut scope_file = root.create_new(WORKSPACE_SCOPE_NAME)?;
    scope_file.write_all(&binding.encode())?;
    scope_file.sync_all()?;
    let identity = file_identity(&scope_file)?;
    root.sync_namespace()?;
    Ok(identity)
}
