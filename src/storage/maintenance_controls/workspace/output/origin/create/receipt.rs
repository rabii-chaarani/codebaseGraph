use super::{NativeError, WorkspaceOutputBinding};
use crate::storage::locks::{created_file_nonce, set_created_file_nonce};
use crate::storage::maintenance_controls::{invalid_control_io, workspace_receipt_nonce};
use std::fs::File;

pub(super) fn check(
    file: &File,
    binding: WorkspaceOutputBinding,
    create: bool,
) -> Result<(), NativeError> {
    let nonce = workspace_receipt_nonce(
        binding.incarnation,
        binding.parent,
        binding.output,
        binding.operation,
    );
    if create {
        set_created_file_nonce(file, &nonce)?;
    } else if created_file_nonce(file)? != Some(nonce) {
        return Err(invalid_control_io().into());
    }
    Ok(())
}
