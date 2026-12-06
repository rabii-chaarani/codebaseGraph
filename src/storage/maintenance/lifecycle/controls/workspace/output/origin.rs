use super::lease::WorkspaceOutputLease;
use crate::storage::locks::FileIdentity;
use std::fs::File;

mod access;
mod create;
mod io;
mod nonce;

pub(in crate::storage::maintenance::lifecycle::controls) use create::create_workspace_origin;
pub(crate) use nonce::workspace_receipt_nonce;

/// Origin metadata that borrows the live output writer and mutation guards.
pub(crate) struct WorkspaceOriginFile<'a> {
    file: File,
    identity: FileIdentity,
    name: [u8; 64],
    scope: &'a WorkspaceOutputLease,
}
