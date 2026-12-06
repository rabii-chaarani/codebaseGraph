use super::lease::WorkspaceOutputLease;
use crate::storage::locks::FileIdentity;
use std::fs::File;

mod access;
mod create;
mod io;

pub(in crate::storage::maintenance_controls) use create::create_workspace_origin;

/// Origin metadata that borrows the live output writer and mutation guards.
pub(crate) struct WorkspaceOriginFile<'a> {
    file: File,
    identity: FileIdentity,
    name: [u8; 64],
    scope: &'a WorkspaceOutputLease,
}
