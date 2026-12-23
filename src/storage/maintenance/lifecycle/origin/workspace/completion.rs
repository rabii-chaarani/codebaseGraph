mod sequence;

use super::{creation::write_synced, facts::WorkspaceOriginFacts, frame::encode};
use crate::error::NativeError;
use std::io::ErrorKind;
use {
    crate::storage::maintenance::lifecycle::controls::WorkspaceCompletedOutput,
    crate::storage::maintenance::lifecycle::controls::WorkspaceOriginFile,
};

/// A completed producer retains its creation, writer and reference mutation.
/// Only its own matching partial completion prefixes are resumed.
pub(crate) fn record_completed_workspace_output(
    output: &WorkspaceCompletedOutput,
) -> Result<(), NativeError> {
    let mut receipt = open_or_bind(output)?;
    let bound = WorkspaceOriginFacts::bound(output.origin_binding(), receipt.identity());
    let complete = bound.completed(output.len(), output.digest());
    sequence::append(&mut receipt, &encode(bound), &encode(complete))
}

fn open_or_bind(output: &WorkspaceCompletedOutput) -> Result<WorkspaceOriginFile<'_>, NativeError> {
    match output.open_origin() {
        Ok(receipt) => Ok(receipt),
        Err(NativeError::Io(error)) if error.kind() == ErrorKind::NotFound => {
            let mut receipt = output.create_origin()?;
            let bound = WorkspaceOriginFacts::bound(output.origin_binding(), receipt.identity());
            write_synced(&mut receipt, &encode(bound))?;
            Ok(receipt)
        }
        Err(error) => Err(error),
    }
}

impl crate::storage::maintenance::lifecycle::controls::JsonInput {
    pub(crate) fn retire(
        &self,
        parent: &crate::storage::maintenance::lifecycle::controls::StagingParent,
    ) -> Result<(), NativeError> {
        self.retire_verified(parent, confirmed_output)
    }
}

fn confirmed_output(
    receipt: &mut WorkspaceOriginFile<'_>,
    binding: crate::storage::maintenance::lifecycle::controls::WorkspaceOutputBinding,
    len: u64,
    digest: [u8; 32],
) -> Result<bool, NativeError> {
    let bound = WorkspaceOriginFacts::bound(binding, receipt.identity());
    let complete = bound.completed(len, digest);
    sequence::prefix::already_complete(receipt, &encode(bound), &encode(complete))
}
