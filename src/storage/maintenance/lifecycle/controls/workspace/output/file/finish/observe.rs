use super::{NativeError, WorkspaceOutputFile};
use crate::storage::locks::{created_file_nonce, file_identity, FixedControlKind, FixedFileStamp};
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;

pub(super) fn ready(output: &WorkspaceOutputFile) -> Result<(FixedFileStamp, u64), NativeError> {
    let stamp = FixedFileStamp::capture(&output.file, FixedControlKind::File)
        .map_err(|_| invalid_control_io())?;
    let accepted = output.accepted.ok_or_else(invalid_control_io)?;
    let binding = output.binding;
    if stamp.identity() != binding.output
        || stamp.len() != accepted
        || created_file_nonce(&output.file)? != Some(binding.operation)
        || file_identity(
            &output
                .parent
                .open_readonly_file(&binding.name[..binding.name_len as usize])?,
        )? != binding.output
    {
        return Err(invalid_control_io().into());
    }
    Ok((stamp, accepted))
}
